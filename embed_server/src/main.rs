use std::num::NonZeroUsize;
use std::sync::Mutex;

use embeddings::Embeddings;
use embeddings::EmbeddingsLruCache;
use rouille::router;
use rouille::Request;
use rouille::Response;

use serde::{Deserialize, Serialize};

mod chunking;
mod compress;
mod embeddings;

#[derive(Deserialize)]
struct EmbeddingRequest {
    input: Vec<String>,
}

#[derive(Serialize)]
struct EmbeddingResponse {
    embeddings: Vec<Vec<f32>>,
}

thread_local! {
    static EMBEDDINGS: Embeddings = Embeddings::new();
}

fn main() {
    println!("Starting server on http://localhost:11434");

    // Use an LRU cache to store embeddings.
    let lru = Mutex::new(EmbeddingsLruCache::new(NonZeroUsize::new(1000).unwrap()));

    rouille::start_server("localhost:11434", move |request: &Request| {
        router!(request,
            (POST) (/api/embed) => {
                EMBEDDINGS.with(|embeddings| {
                    let data = request.data().expect("Failed to read request body");
                    let embedding_request: EmbeddingRequest = serde_json::from_reader(data).expect("Failed to parse JSON");
                    let output = unsafe { embeddings.get_embeddings(&embedding_request.input, &lru) };

                    Response::json(&EmbeddingResponse {
                        embeddings: output,
                    })
                })
            },
            _ => Response::empty_404()
        )
    });
}
