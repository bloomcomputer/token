use std::str::FromStr;
use std::sync::Mutex;
use std::{num::NonZeroUsize, path::PathBuf};

use rouille::{router, Request, Response};
use serde::{Deserialize, Serialize};

use compress::decompress_bpe_zstd;
use database::Database;
use embeddings::{Embeddings, EmbeddingsLruCache};

mod chunking;
mod compress;
mod database;
mod embeddings;

thread_local! {
    static EMBEDDINGS: Embeddings = Embeddings::new();
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    // Calculate the dot product.
    let dot_product = a.iter().zip(b.iter()).map(|(a, b)| a * b).sum::<f32>();

    // Calculate the magnitudes.
    let magnitude_a = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let magnitude_b = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    // Calculate the cosine similarity.
    dot_product / (magnitude_a * magnitude_b)
}

fn main() {
    println!("Starting server on http://localhost:11434");

    let database = Mutex::new(Database::new(
        &PathBuf::from_str("/Users/michael/.embed_server").unwrap(),
    ));
    // Use an LRU cache to store embeddings.
    let lru = Mutex::new(EmbeddingsLruCache::new(NonZeroUsize::new(1000).unwrap()));

    rouille::start_server("localhost:11434", move |request: &Request| {
        router!(request,
            (POST) (/api/embed) => {
                #[derive(Deserialize)]
                struct RequestType {
                    input: Vec<String>,
                }

                #[derive(Serialize)]
                struct ResponseType {
                    embeddings: Vec<Vec<f32>>,
                }

                let data = request.data().expect("Failed to read request body");
                let request: RequestType = serde_json::from_reader(data).expect("Failed to parse JSON");
                let output = EMBEDDINGS.with(|embeddings| {
                    unsafe { embeddings.get_embeddings(&request.input, &lru) }
                });

                Response::json(&ResponseType {
                    embeddings: output,
                })
            },
            (POST) (/api/archive) => {
                #[derive(Deserialize)]
                struct RequestType {
                    url: String,
                    html: String
                }

                let data = request.data().expect("Failed to read request body");
                let request_info: RequestType = serde_json::from_reader(data).expect("Failed to parse JSON");

                // Archive the page in the database.
                EMBEDDINGS.with(|embeddings| {
                    database.lock().unwrap().archive(&request_info.url, &request_info.html, embeddings, &lru);
                });

                println!("Archived {}", request_info.url);

                Response::empty_204()
            },
            (POST) (/api/get) => {
                #[derive(Deserialize)]
                struct RequestType {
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
                struct ResponseType {
                    embeddings: Vec<f32>,
                    similar_chunks: Vec<SimilarChunk>,
                }

                let data = request.data().expect("Failed to read request body");
                let request_info: RequestType = serde_json::from_reader(data).expect("Failed to parse JSON");

                let mut chunks_compressed = Vec::<SimilarChunkCompressed>::new();
                let output = EMBEDDINGS.with(|embeddings| {
                    unsafe { embeddings.get_embeddings(&["Represent this sentence for searching relevant passages: ".to_string() + &request_info.search], &lru) }
                });

               for (url, archive) in database.lock().unwrap().list_all() {
                    let chunks = archive.chunks;
                    for chunk in chunks {
                        let similarity = cosine_similarity(&output[0], &chunk.embeddings);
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

                Response::json(&ResponseType {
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
                struct ResponseType {
                    chunks: Vec<ResponseChunk>
                }

                let values: Vec<ResponseChunk> = database.lock().unwrap().list_all().into_iter().flat_map(|(url, archive)| {
                    archive.chunks.into_iter().map(|chunk| {
                        ResponseChunk {
                            url: url.clone(),
                            html: decompress_bpe_zstd(&chunk.compressed).unwrap(),
                            embeddings: chunk.embeddings
                        }
                    }).collect::<Vec<_>>()
                }).collect();

                Response::json(&ResponseType {
                    chunks: values
                })
            },
            _ => Response::empty_404()
        )
    });
}
