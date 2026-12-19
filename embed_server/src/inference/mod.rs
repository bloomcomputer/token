use std::fs::File;
use std::time::Instant;

use anyhow::{Error, Result};
use candle_transformers::utils::apply_repeat_penalty;
use serde::{Deserialize, Serialize};
use tokenizers::Tokenizer;
use xxhash_rust::xxh3::xxh3_64;

use candle_core::quantized::gguf_file;
use candle_core::{Device, Tensor};
use candle_transformers::generation::{LogitsProcessor, Sampling};

use quantized_llama::ModelWeights;
use token_output_stream::TokenOutputStream;

mod quantized_llama;
mod token_output_stream;

#[derive(Debug)]
pub struct LlamaModel {
    pub model: ModelWeights,
    pub tokenizer: Tokenizer,
    pub device: Device,
}

pub fn setup_llama_model() -> Result<LlamaModel> {
    let model_path = std::env::var("LLAMA_MODEL_PATH")
        .unwrap_or_else(|_| "Llama-3.2-1B-Instruct-Q4_K_S.gguf".to_string());
    let mut file = File::open(&model_path)?;

    let start = Instant::now();
    let device = Device::new_metal(0)?;

    let model = gguf_file::Content::read(&mut file)?;
    let model = ModelWeights::from_gguf(model, &mut file, &device)?;
    println!("Loaded model in {:.2}s", start.elapsed().as_secs_f32());

    let tokenizer = Tokenizer::from_bytes(include_bytes!("../tokenizers/tokenizer_llama3_2.json"))
        .map_err(Error::msg)?;

    Ok(LlamaModel {
        model,
        tokenizer,
        device,
    })
}

#[derive(Debug, Deserialize)]
pub struct InferenceRequest {
    pub system: Option<String>,
    pub user: String,
    pub assistant: Option<String>,

    pub temperature: Option<f64>,
    pub max_tokens: Option<usize>,

    /// Similar to its stop_token counterpart, this field allows you to specify a string sequence
    /// that stops the generation.
    ///
    /// This is so individual requests don't need to be token aware.
    pub stop_sequence: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InferenceUsage {
    pub avg_prompt_tok_per_sec: f32,
    pub avg_compl_tok_per_sec: f32,
}

fn build_chat_message(request: &InferenceRequest) -> String {
    let mut message = "".to_string();
    if let Some(system) = &request.system {
        message.push_str(&format!(
            "<|start_header_id|>system<|end_header_id|>\n{}\n<|eot_id|>",
            system
        ));
    }

    message.push_str(&format!(
        "<|start_header_id|>user<|end_header_id|>\n{}\n<|eot_id|>",
        request.user
    ));

    message += "<|start_header_id|>assistant<|end_header_id|>\n";
    if let Some(assistant) = &request.assistant {
        message.push_str(assistant);
    }

    message
}

pub fn run_llama_inference(
    model: &mut LlamaModel,
    request: &InferenceRequest,
    mut on_chunk: impl FnMut(&str),
) -> Result<InferenceUsage> {
    let device = &model.device;
    let tokenizer = &model.tokenizer;
    let model = &mut model.model;

    // Reference:
    // https://huggingface.co/meta-llama/Llama-3.2-3B-Instruct/blob/main/generation_config.json
    let sample_len: usize = 1000;
    let temperature: f64 = request.temperature.unwrap_or(0.0);
    let top_p: f64 = 0.9;

    let repeat_penalty: f32 = 1.1;
    let repeat_last_n: usize = 64;

    let chat_message = build_chat_message(request);
    // Don't forget to call immediately with the assistant message if provided.
    if let Some(assistant) = &request.assistant {
        on_chunk(assistant);
    }

    let seed: u64 = xxh3_64(chat_message.as_bytes());

    let eos_token = *tokenizer.get_vocab(true).get("<|eot_id|>").unwrap();

    let mut tos = TokenOutputStream::new(tokenizer);
    let tokens = tokenizer.encode(chat_message, true).map_err(Error::msg)?;

    let prompt_tokens = [tokens.get_ids()].concat();
    let to_sample = request.max_tokens.unwrap_or(sample_len.saturating_sub(1));
    let prompt_tokens = if prompt_tokens.len() + to_sample > quantized_llama::MAX_SEQ_LEN - 10 {
        let to_remove = prompt_tokens.len() + to_sample + 10 - quantized_llama::MAX_SEQ_LEN;
        prompt_tokens[prompt_tokens.len().saturating_sub(to_remove)..].to_vec()
    } else {
        prompt_tokens
    };
    let mut all_tokens = vec![];

    let mut logits_processor = {
        let sampling = if temperature <= 0.001 {
            Sampling::ArgMax
        } else {
            Sampling::TopP {
                p: top_p,
                temperature,
            }
        };
        LogitsProcessor::from_sampling(seed, sampling)
    };

    let start_prompt_processing = Instant::now();
    let mut next_token = {
        let input = Tensor::new(prompt_tokens.as_slice(), device)?.unsqueeze(0)?;
        let logits = model.forward(&input, 0)?;
        let logits = logits.squeeze(0)?;
        logits_processor.sample(&logits)?
    };

    let mut content_for_stop = String::new();
    content_for_stop.reserve_exact(quantized_llama::MAX_SEQ_LEN);

    let prompt_dt = start_prompt_processing.elapsed();
    all_tokens.push(next_token);

    if let Some(t) = tos.next_token(next_token)? {
        content_for_stop.push_str(&t);
        on_chunk(&t);
    }

    let start_post_prompt = Instant::now();
    let mut sampled = 0;

    for index in 0..to_sample {
        let input = Tensor::new(&[next_token], device)?.unsqueeze(0)?;
        let logits = model.forward(&input, prompt_tokens.len() + index)?;
        let logits = logits.squeeze(0)?;
        let logits = if repeat_penalty == 1. {
            logits
        } else {
            let start_at = all_tokens.len().saturating_sub(repeat_last_n);
            apply_repeat_penalty(&logits, repeat_penalty, &all_tokens[start_at..])?
        };
        next_token = logits_processor.sample(&logits)?;
        all_tokens.push(next_token);
        if let Some(t) = tos.next_token(next_token)? {
            content_for_stop.push_str(&t);
            on_chunk(&t);
        }
        sampled += 1;
        if let Some(stop_sequence) = &request.stop_sequence {
            if content_for_stop.contains(stop_sequence) {
                break;
            }
        }
        if next_token == eos_token {
            break;
        };
    }

    if let Some(t) = tos.decode_rest().map_err(candle_core::Error::msg)? {
        on_chunk(&t);
    }

    let dt = start_post_prompt.elapsed();
    Ok(InferenceUsage {
        avg_prompt_tok_per_sec: prompt_tokens.len() as f32 / prompt_dt.as_secs_f32(),
        avg_compl_tok_per_sec: sampled as f32 / dt.as_secs_f32(),
    })
}

pub fn run_llama_inference_sync(
    model: &mut LlamaModel,
    request: &InferenceRequest,
) -> Result<(String, InferenceUsage)> {
    let mut content = String::new();
    content.reserve_exact(quantized_llama::MAX_SEQ_LEN);

    let usage = run_llama_inference(model, request, |chunk| {
        content.push_str(chunk);
    })?;

    println!("content: {}", content);
    println!("usage: {:?}", usage);

    Ok((content, usage))
}
