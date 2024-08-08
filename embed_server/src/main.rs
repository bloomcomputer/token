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
                let request: RequestType = serde_json::from_reader(data).expect("Failed to parse JSON");

                // Archive the page in the database.
                EMBEDDINGS.with(|embeddings| {
                    database.lock().unwrap().archive(&request.url, &request.html, embeddings, &lru);
                });

                println!("Archived {}", request.url);
                Response::empty_204()
            },
            (GET) (/api/list_all) => {
                #[derive(Serialize)]
                struct ResponseChunk {
                    html: String,
                    embeddings: Vec<f32>
                }

                #[derive(Serialize)]
                struct ResponseItem {
                    url: String,
                    chunks: Vec<ResponseChunk>
                }

                #[derive(Serialize)]
                struct ResponseType {
                    urls: Vec<ResponseItem>
                }

                let urls = database.lock().unwrap().list_all().into_iter().map(|(url, archive)| {
                    let chunks = archive.chunks.into_iter().map(|chunk| {
                        ResponseChunk {
                            html: decompress_bpe_zstd(&chunk.compressed).unwrap(),
                            embeddings: chunk.embeddings
                        }
                    }).collect();

                    ResponseItem {
                        url,
                        chunks
                    }
                }).collect();

                Response::json(&ResponseType {
                    urls,
                })
            },
            _ => Response::empty_404()
        )
    });
}
