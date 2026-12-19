use std::env;
use std::fs::{read_dir, File};
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::{num::NonZeroUsize, path::PathBuf};

use rouille::{router, Request, Response};
use serde::{Deserialize, Serialize};

use arctic_ane::cosine_similarity;

use compress::decompress_bpe_zstd;
use database::{ArchiveRequest, Database};
use embeddings::{Embeddings, EmbeddingsLruCache};
use inference::{run_llama_inference_sync, setup_llama_model, InferenceRequest};

mod bm25;
mod chunking;
mod compress;
mod database;
mod embeddings;
mod inference;

thread_local! {
    static EMBEDDINGS: Embeddings = Embeddings::new();
}

fn default_db_path() -> PathBuf {
    if let Ok(path) = env::var("TOKEN_DB_PATH") {
        return PathBuf::from(path);
    }
    if let Ok(home) = env::var("HOME") {
        return PathBuf::from(home).join(".embed_server");
    }
    PathBuf::from(".embed_server")
}

fn main() {
    let db_path = default_db_path();
    let database = Mutex::new(Database::new(&db_path).unwrap());
    // Use an LRU cache to store embeddings.
    let lru = Mutex::new(EmbeddingsLruCache::new(NonZeroUsize::new(1000).unwrap()));

    let model = Arc::new(Mutex::new(setup_llama_model().unwrap()));

    println!("Starting server on http://localhost:11434");

    rouille::start_server("localhost:11434", move |request: &Request| {
        router!(request,
            (POST) (/api/embed) => {
                #[derive(Deserialize)]
                struct EmbedRequest {
                    input: Vec<String>,
                }

                #[derive(Serialize)]
                struct EmbedResponse {
                    embeddings: Vec<Vec<f32>>,
                }

                let data = request.data().expect("Failed to read request body");
                let request: EmbedRequest = serde_json::from_reader(data).expect("Failed to parse JSON");
                let output = EMBEDDINGS.with(|embeddings| {
                    unsafe { embeddings.get_embeddings(&request.input, &lru) }
                });

                Response::json(&EmbedResponse {
                    embeddings: output,
                })
            },
            (POST) (/api/completion) => {
                let data = request.data().expect("Failed to read request body");
                let request: InferenceRequest = serde_json::from_reader(data).expect("Failed to parse JSON");

                let output = run_llama_inference_sync(&mut model.lock().unwrap(), &request).unwrap();
                Response::json(&output)
            },
            (POST) (/api/archive) => {
                let data = request.data().expect("Failed to read request body");
                let request: ArchiveRequest = serde_json::from_reader(data).expect("Failed to parse JSON");

                // Archive the page in the database.
                EMBEDDINGS.with(|embeddings| {
                    database.lock().unwrap().archive(&request, embeddings, &lru).unwrap();
                });

                println!("Archived {}", request.url);

                Response::empty_204()
            },
            (GET) (/api/archive_backfill) => {
                let path = env::var("TOKEN_BACKFILL_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("embed_playground/output"));
                // Read and parse all the JSON files in the directory.
                for entry in read_dir(path).unwrap() {
                    let entry = entry.unwrap();
                    let path = entry.path();
                    if path.extension().unwrap() == "json" {
                        let file = File::open(&path).unwrap();
                        let reader = BufReader::new(file);
                        let request: ArchiveRequest = serde_json::from_reader(reader).unwrap();

                        // Archive the page in the database.
                        EMBEDDINGS.with(|embeddings| {
                            database.lock().unwrap().archive(&request, embeddings, &lru).unwrap();
                        });

                        println!("Archived {}", request.url);
                    }
                }

                Response::empty_204()
            },
            (POST) (/api/get) => {
                #[derive(Deserialize)]
                struct GetRequest {
                    search: String,
                    k: usize,
                }

                struct SimilarChunkCompressed {
                    url: String,
                    compressed: Vec<u8>,
                    similarity: f32,
                }

                #[derive(Serialize)]
                struct SimilarChunk {
                    url: String,
                    html: String,
                    similarity: f32,
                }

                #[derive(Serialize)]
                struct GetResponse {
                    embeddings: Vec<f32>,
                    similar_chunks: Vec<SimilarChunk>,
                }

                let data = request.data().expect("Failed to read request body");
                let request_info: GetRequest = serde_json::from_reader(data).expect("Failed to parse JSON");

                let mut chunks_compressed = Vec::<SimilarChunkCompressed>::new();
                let output = EMBEDDINGS.with(|embeddings| {
                    unsafe { embeddings.get_embeddings(&["Represent this sentence for searching relevant passages: ".to_string() + &request_info.search], &lru) }
                });

               for (url, archive) in database.lock().unwrap().list_all().unwrap() {
                    let chunks = archive.chunks;
                    for chunk in chunks {
                        let similarity = cosine_similarity(&output[0], &chunk.embeddings);
                        // Don't cache the decompressed chunk, so we can let the memory be freed.
                        let fulltext_similarity = bm25::normalized_bm25_score(&decompress_bpe_zstd(&chunk.compressed).unwrap(), &request_info.search);

                        let similarity = similarity * 0.7 + fulltext_similarity * 0.3;
                        chunks_compressed.push(SimilarChunkCompressed {
                            url: url.clone(),
                            compressed: chunk.compressed,
                            similarity
                        });
                    }
                }

                // Sort by descending similarity.
                chunks_compressed.sort_by(|a, b| {
                    b.similarity.partial_cmp(&a.similarity).unwrap()
                });

                // Decompress the top k chunks.
                let similar_chunks = chunks_compressed.into_iter().take(request_info.k).map(|chunk| {
                    SimilarChunk {
                        url: chunk.url.clone(),
                        html: decompress_bpe_zstd(&chunk.compressed).unwrap(),
                        similarity: chunk.similarity
                    }
                }).collect();

                Response::json(&GetResponse {
                    embeddings: output[0].clone(),
                    similar_chunks,
                })
            },
            (GET) (/api/list_all) => {
                #[derive(Serialize)]
                struct ResponseChunk {
                    url: String,
                    html: String,
                    embeddings: Vec<f32>
                }

                #[derive(Serialize)]
                struct ListAllResponse {
                    chunks: Vec<ResponseChunk>
                }

                let values: Vec<ResponseChunk> = database.lock().unwrap().list_all().unwrap().into_iter().flat_map(|(url, archive)| {
                    archive.chunks.into_iter().map(|chunk| {
                        ResponseChunk {
                            url: url.clone(),
                            html: decompress_bpe_zstd(&chunk.compressed).unwrap(),
                            embeddings: chunk.embeddings
                        }
                    }).collect::<Vec<_>>()
                }).collect();

                Response::json(&ListAllResponse {
                    chunks: values
                })
            },
            _ => Response::empty_404()
        )
    });
}
