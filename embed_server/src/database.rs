use std::hash::{DefaultHasher, Hash, Hasher};
use std::{path::PathBuf, sync::Mutex};

use heed::types::{SerdeBincode, Str};
use heed::{Env, EnvOpenOptions};
use serde::{Deserialize, Serialize};

use anyhow::Result;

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
    pub hash: u64,
    // The compressed chunks of the page.
    pub chunks: Vec<CompressedChunk>,
}

#[derive(Deserialize)]
pub struct ArchiveRequest {
    pub url: String,
    pub title: String,
    pub description: Option<String>,
    pub html: String,
}

fn _compressed_chunks_from_html(
    request: &ArchiveRequest,
    embeddings: &Embeddings,
    embeddings_lru_cache: &Mutex<EmbeddingsLruCache>,
) -> Result<Vec<CompressedChunk>> {
    let sentences = cluster_semantic_chunker(
        &request.html,
        |input| {
            // Get the embeddings for the input.
            unsafe { embeddings.get_embeddings(input, embeddings_lru_cache) }
        },
        /* max_cluster_size: */ None,
    );

    // Prepend url+\n+title+\n+description+\n to the sentences.
    let sentences: Vec<String> = sentences
        .into_iter()
        .map(|s| {
            if let Some(description) = &request.description {
                format!(
                    "{}\n<title>{}</title>\n<desc>{}</desc>\n{}",
                    &request.url, &request.title, description, s
                )
            } else {
                format!("{}\n<title>{}</title>\n{}", &request.url, &request.title, s)
            }
        })
        .collect();

    let embeddings = unsafe { embeddings.get_embeddings(&sentences, embeddings_lru_cache) };

    let mut compressed_chunks = Vec::new();
    for (sentence, embedding) in sentences.iter().zip(embeddings.iter()) {
        let compressed = compress_bpe_zstd(sentence)?;
        compressed_chunks.push(CompressedChunk {
            compressed,
            embeddings: embedding.clone(),
        });
    }

    Ok(compressed_chunks)
}

pub type DatabaseInner = heed::Database<Str, SerdeBincode<Archive>>;

pub struct Database {
    env: Env,
    db: DatabaseInner,
}

impl Database {
    pub fn new(path: &PathBuf) -> Result<Self> {
        std::fs::create_dir_all(path)?;
        let env = unsafe {
            EnvOpenOptions::new()
                // Max size is 1 TiB, so effectively unlimited.
                .map_size(1_099_511_627_776)
                .open(path)?
        };

        // We open the default unnamed database.
        let mut wtxn = env.write_txn()?;
        let db: DatabaseInner = env.create_database(&mut wtxn, None)?;
        wtxn.commit()?;

        Ok(Database { env, db })
    }

    pub fn archive(
        &self,
        request: &ArchiveRequest,
        embeddings: &Embeddings,
        embeddings_lru_cache: &Mutex<EmbeddingsLruCache>,
    ) -> Result<()> {
        fn calculate_hash<T: Hash>(t: &T) -> u64 {
            let mut s = DefaultHasher::new();
            t.hash(&mut s);
            s.finish()
        }

        let url = &request.url;
        let html = &request.html;

        let store_key = url;
        let hash = calculate_hash(&html);

        let env = &self.env;
        let db = &self.db;

        // Check the stored hashes first.
        {
            let rtxn = env.read_txn()?;
            if let Some(value) = db.get(&rtxn, store_key)? {
                if value.hash == hash {
                    // The archive is already stored in the database.
                    return Ok(());
                }
            }
        }

        let chunks = _compressed_chunks_from_html(request, embeddings, embeddings_lru_cache)?;
        let archive = Archive { hash, chunks };

        // Write the archive to the database.
        {
            let mut wtxn = env.write_txn()?;
            db.put(&mut wtxn, store_key, &archive)?;
            wtxn.commit()?;
        }

        Ok(())
    }

    pub fn list_all(&self) -> Result<Vec<(String, Archive)>> {
        let env = &self.env;
        let db = &self.db;

        let rtxn = env.read_txn()?;
        let mut archives: Vec<(String, Archive)> = Vec::new();
        for result in db.iter(&rtxn)? {
            let (key, value) = result?;
            let archive = value;
            archives.push((key.to_string(), archive));
        }

        Ok(archives)
    }
}
