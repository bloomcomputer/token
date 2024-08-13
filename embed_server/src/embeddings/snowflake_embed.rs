use std::{ffi::OsStr, path::PathBuf, str::FromStr};

use tokenizers::tokenizer::Tokenizer;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_core_ml::{MLFeatureProvider, MLModel};
use objc2_foundation::{NSArray, NSNumber, NSString, NSURL};

use maplit::hashmap;
use thiserror::Error;

use super::coreml::{CoreMLError, FeatureProvider, FeatureProviderValue};

const TOKEN_LENGTH: usize = 512;

pub struct SnowflakeEmbedModelOutput {
    /// If we generalize this library in the future, we'll likely need some sort
    /// of tensor implementation.
    pub embedding: Vec<f32>,
}

#[derive(Error, Debug)]
pub enum SnowflakeEmbedModelError {
    #[error("Path is not valid: {0}")]
    PathNotValid(PathBuf),
    #[error("Path is not a directory with .mlmodelc: {0}")]
    PathNotMLModelC(PathBuf), // Not a CoreML model.

    #[error("Error tokenizing text")]
    TokenizerError(tokenizers::Error),

    #[error("Feature value not found in inference output: {0}")]
    FeatureValueNotFound(String),
    #[error("Feature value is not an MLMultiArray")]
    FeatureValueNotMultiArray,

    #[error("Error from CoreML")]
    CoreMLError(CoreMLError),
}

pub struct SnowflakeEmbedModel {
    tokenizer: Tokenizer,
    model: Retained<MLModel>,
}

impl SnowflakeEmbedModel {
    pub fn load(path: PathBuf) -> Result<SnowflakeEmbedModel, SnowflakeEmbedModelError> {
        // Make sure the path is valid first, and is a directory ending in .mlmodelc.
        if !path.is_dir() {
            return Err(SnowflakeEmbedModelError::PathNotValid(path));
        }
        if path.extension() != Some(OsStr::new("mlmodelc")) {
            return Err(SnowflakeEmbedModelError::PathNotMLModelC(path));
        }

        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.
        //    a. The url is verified to be a valid URL before passing to this method.
        let url = unsafe { NSURL::fileURLWithPath(&NSString::from_str(path.to_str().unwrap())) };

        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.
        //    a. The url is verified to be a valid URL before passing to this method.
        let model = unsafe {
            MLModel::modelWithContentsOfURL_error(&url)
                .map_err(CoreMLError::from)
                .map_err(SnowflakeEmbedModelError::CoreMLError)?
        };

        // Load the model from the URL
        Ok(SnowflakeEmbedModel {
            tokenizer: Tokenizer::from_str(include_str!(
                "../tokenizers/tokenizer_arctic_embed.json"
            ))
            .map_err(SnowflakeEmbedModelError::TokenizerError)?,
            model,
        })
    }

    pub unsafe fn predict(
        &self,
        input_ids: &[u32],
        attention_mask: &[u32],
    ) -> Result<SnowflakeEmbedModelOutput, SnowflakeEmbedModelError> {
        let input = FeatureProvider::new(hashmap! {
            "input_ids" => FeatureProviderValue::MultiArrayU32(input_ids),
            "attention_mask" => FeatureProviderValue::MultiArrayU32(attention_mask),
        })
        .map_err(SnowflakeEmbedModelError::CoreMLError)?;

        // Predict the features and get the output as an MLFeatureProvider.
        let output = self
            .model
            .predictionFromFeatures_error(ProtocolObject::from_ref(&*input))
            .map_err(CoreMLError::from)
            .map_err(SnowflakeEmbedModelError::CoreMLError)?;

        // Shadow with the "last_hidden_state" feature value.
        let output = match output.featureValueForName(&NSString::from_str("last_hidden_state")) {
            Some(output) => output,
            None => {
                return Err(SnowflakeEmbedModelError::FeatureValueNotFound(
                    "last_hidden_state".to_string(),
                ))
            }
        };

        // Shadow with the MLMultiArray value.
        let output = output
            .multiArrayValue()
            .ok_or(SnowflakeEmbedModelError::FeatureValueNotMultiArray)?;

        // Shadow with the underlying data.
        //
        // This is likely not the most efficient way to do this, but it's the
        // most straightforward.
        let mut embedding: Vec<f32> = vec![];
        for i in 0..384 {
            let key = vec![
                NSNumber::new_isize(0),
                NSNumber::new_isize(0),
                NSNumber::new_isize(i),
            ];

            embedding.push(
                output
                    .objectForKeyedSubscript(NSArray::from_vec(key).as_ref())
                    .floatValue(),
            );
        }

        // Set any values not in the attention mask to 0.
        for i in 0..embedding.len() {
            if attention_mask[i] == 0 {
                embedding[i] = 0.0;
            }
        }

        Ok(SnowflakeEmbedModelOutput { embedding })
    }

    pub unsafe fn predict_with_text(
        &self,
        text: &str,
    ) -> Result<SnowflakeEmbedModelOutput, SnowflakeEmbedModelError> {
        let text_to_embed = text;
        let encoding = self
            .tokenizer
            .encode(text_to_embed, true)
            .map_err(SnowflakeEmbedModelError::TokenizerError)?;

        // If the encoding is less than token length, pad it with tokens of type 0.
        let mut ids = encoding.get_ids().to_vec();
        let mut attention_mask = encoding.get_attention_mask().to_vec();

        while ids.len() < TOKEN_LENGTH {
            ids.push(0);
        }
        while attention_mask.len() < TOKEN_LENGTH {
            attention_mask.push(0);
        }

        // Truncate the input if it's too long.
        ids.truncate(TOKEN_LENGTH);
        attention_mask.truncate(TOKEN_LENGTH);

        self.predict(&ids, &attention_mask)
    }
}
