mod coreml;
mod snowflake_embed;

use std::sync::Mutex;

use snowflake_embed::SnowflakeEmbedModel;

pub type EmbeddingsLruCache = lru::LruCache<String, Vec<f32>>;

pub struct Embeddings {
    snowflake_embed: SnowflakeEmbedModel,
}

impl Embeddings {
    pub fn new() -> Self {
        Embeddings {
            snowflake_embed: SnowflakeEmbedModel::load(
                "/Users/michael/Projects/smart-history/embed_server/model/SnowflakeArcticEmbed.mlmodelc/"
                    .into(),
            )
            .unwrap(),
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
                Ok(output) => embeddings.push(output.pooler_output),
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
