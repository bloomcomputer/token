use arctic_ane::SnowflakeEmbedModel;
use std::path::PathBuf;
use std::sync::Mutex;

pub type EmbeddingsLruCache = lru::LruCache<String, Vec<f32>>;

pub struct Embeddings {
    snowflake_embed: SnowflakeEmbedModel,
}

impl Embeddings {
    pub fn new() -> Self {
        let model_path = std::env::var("ARCTIC_MODEL_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("SnowflakeArcticEmbed.mlmodelc"));

        Embeddings {
            snowflake_embed: SnowflakeEmbedModel::load(model_path)
                .expect("Failed to load Snowflake Arctic Embed Core ML model (set ARCTIC_MODEL_PATH)"),
        }
    }

    pub unsafe fn get_embeddings(
        &self,
        input: &[String],
        lru: &Mutex<EmbeddingsLruCache>,
    ) -> Vec<Vec<f32>> {
        let mut embeddings: Vec<Vec<f32>> = vec![];

        for input in input {
            // Check the cache first.
            if let Some(embedding) = lru.lock().unwrap().get(input) {
                embeddings.push(embedding.clone());
                continue;
            }

            let output = self.snowflake_embed.predict_with_text(input);
            match output {
                Ok(output) => embeddings.push(output.embedding),
                // FIXME(mbullington): This should return Result<?> instead.
                Err(e) => println!("Error: {:?} {:?}", input, e),
            }

            // Cache the result.
            lru.lock()
                .unwrap()
                .put(input.clone(), embeddings.last().unwrap().clone());
        }

        embeddings
    }
}
