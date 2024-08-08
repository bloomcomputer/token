use std::hash::{DefaultHasher, Hash, Hasher};
use std::{path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};

use crate::{
    chunking::cluster_semantic_chunker,
    compress::compress_bpe_zstd,
    embeddings::{Embeddings, EmbeddingsLruCache},
};

#[derive(Serialize, Deserialize)]
pub struct CompressedChunk {
    // The chunk is compressed using BPE+ZSTD algorithm.
    pub compressed: Vec<u8>,
    pub embeddings: Vec<f32>,
}

#[derive(Serialize, Deserialize)]
pub struct Archive {
    // The compressed chunks of the page.
    pub chunks: Vec<CompressedChunk>,
}

fn _compressed_chunks_from_html(
    url: &str,
    html: &str,
    embeddings: &Embeddings,
    embeddings_lru_cache: &Mutex<EmbeddingsLruCache>,
) -> Vec<CompressedChunk> {
    let sentences = cluster_semantic_chunker(
        html,
        /* embeddings_func: */
        |input| {
            // Get the embeddings for the input.
            unsafe { embeddings.get_embeddings(input, embeddings_lru_cache) }
        },
        /* max_cluster_size: */ None,
    );

    // Prepend each sentence with {url}\n\n.
    let prepended_sentences = sentences
        .iter()
        .map(|sentence| format!("{}\n\n{}", url, sentence))
        .collect::<Vec<_>>();

    let embeddings =
        unsafe { embeddings.get_embeddings(&prepended_sentences, embeddings_lru_cache) };

    let mut compressed_chunks = Vec::new();
    for (sentence, embedding) in prepended_sentences.iter().zip(embeddings.iter()) {
        let compressed = compress_bpe_zstd(sentence).unwrap();
        compressed_chunks.push(CompressedChunk {
            compressed,
            embeddings: embedding.clone(),
        });
    }

    compressed_chunks
}

pub struct Database {
    db: sled::Db,
}

impl Database {
    pub fn new(path: &PathBuf) -> Self {
        // Load the database from the given path.
        let db = sled::open(path).unwrap();

        Database { db }
    }

    pub fn archive(
        &self,
        url: &str,
        html: &str,
        embeddings: &Embeddings,
        embeddings_lru_cache: &Mutex<EmbeddingsLruCache>,
    ) {
        fn calculate_hash<T: Hash>(t: &T) -> u64 {
            let mut s = DefaultHasher::new();
            t.hash(&mut s);
            s.finish()
        }

        let store_key = url;
        let hash = calculate_hash(&html);

        // The database is a key-value store.
        //
        // The keys are the URLs.
        // The values are strings, that look like "{hash}{json_encoded_archive}".
        if let Some(value) = self.db.get(store_key).unwrap() {
            let value = value.to_vec();
            let stored_hash = u64::from_le_bytes(value[0..8].try_into().unwrap());

            if stored_hash == hash {
                // The archive is already stored in the database.
                return;
            }
        }

        let chunks = _compressed_chunks_from_html(url, html, embeddings, embeddings_lru_cache);
        let archive = Archive { chunks };

        let json_encoded_archive = serde_json::to_string(&archive).unwrap();

        let mut value: Vec<u8> = hash.to_le_bytes().to_vec();
        value.extend(json_encoded_archive.as_bytes());

        self.db.insert(store_key, value).unwrap();
        self.db.flush().unwrap();
    }

    pub fn list_all(&self) -> Vec<(String, Archive)> {
        self.db
            .iter()
            .map(|result| {
                let (key, value) = result.unwrap();
                // Get rid of the hash.
                let value = value[8..].to_vec();

                let archive: Archive = serde_json::from_slice(&value).unwrap();
                (String::from_utf8(key.to_vec()).unwrap(), archive)
            })
            .collect()
    }
}
