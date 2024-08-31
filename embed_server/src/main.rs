use std::str::FromStr;
use std::sync::Mutex;
use std::{num::NonZeroUsize, path::PathBuf};

use rouille::{router, Request, Response};
use serde::{Deserialize, Serialize};

use arctic_silicon::cosine_similarity;

use compress::decompress_bpe_zstd;
use database::Database;
use embeddings::{Embeddings, EmbeddingsLruCache};

mod bm25;
mod chunking;
mod compress;
mod database;
mod embeddings;

fn with_cors(response: Response) -> Response {
    response
        .with_additional_header("Access-Control-Allow-Origin", "*")
        .with_additional_header("Access-Control-Allow-Methods", "POST, GET, OPTIONS")
        .with_additional_header("Access-Control-Allow-Headers", "Content-Type")
}

thread_local! {
    static EMBEDDINGS: Embeddings = Embeddings::new();
}

fn main() {
    println!("Starting server on http://localhost:11434");

    let database = Mutex::new(Database::new(
        &PathBuf::from_str("/Users/michael/.embed_server").unwrap(),
    ));
    // Use an LRU cache to store embeddings.
    let lru = Mutex::new(EmbeddingsLruCache::new(NonZeroUsize::new(1000).unwrap()));

    rouille::start_server("localhost:11434", move |request: &Request| {
        // Add CORS headers for OPTIONS.
        if request.method() == "OPTIONS" {
            return with_cors(Response::text(""));
        }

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

                with_cors(Response::json(&ResponseType {
                    embeddings: output,
                }))
            },
            (POST) (/api/archive) => {
                #[derive(Deserialize)]
                struct RequestType {
                    url: String,
                    html: String
                }

                let data = request.data().expect("Failed to read request body");
                let request_info: RequestType = serde_json::from_reader(data).expect("Failed to parse JSON");

                println!("Embedded {}", request_info.html);

                // Archive the page in the database.
                EMBEDDINGS.with(|embeddings| {
                    database.lock().unwrap().archive(&request_info.url, &request_info.html, embeddings, &lru);
                });

                println!("Archived {}", request_info.url);

                with_cors(Response::empty_204())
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

                with_cors(Response::json(&ResponseType {
                    embeddings: output[0].clone(),
                    similar_chunks,
                }))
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

                with_cors(Response::json(&ResponseType {
                    chunks: values
                }))
            },
            _ => Response::empty_404()
        )
    });
}
