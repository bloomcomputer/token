#![feature(portable_simd)]

use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::{num::NonZeroUsize, path::PathBuf};

use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

use arctic_silicon::cosine_similarity;

use compress::decompress_bpe_zstd;
use database::Database;
use embeddings::{Embeddings, EmbeddingsLruCache};
use inference::{run_llama_inference_sync, setup_llama_model, InferenceRequest, LlamaModel};

mod bm25;
mod chunking;
mod compress;
mod database;
mod embeddings;
mod inference;

thread_local! {
    static EMBEDDINGS: Embeddings = Embeddings::new();
}

#[derive(Deserialize)]
struct EmbedRequest {
    input: Vec<String>,
}

#[post("/api/embed")]
async fn embed(
    lru: web::Data<Arc<Mutex<EmbeddingsLruCache>>>,
    request: web::Json<EmbedRequest>,
) -> impl Responder {
    #[derive(Serialize)]
    struct EmbedResponse {
        embeddings: Vec<Vec<f32>>,
    }

    let output =
        EMBEDDINGS.with(|embeddings| unsafe { embeddings.get_embeddings(&request.input, &lru) });
    web::Json(EmbedResponse { embeddings: output })
}

#[post("/api/completion")]
async fn completion(
    model: web::Data<Arc<Mutex<LlamaModel>>>,
    request: web::Json<InferenceRequest>,
) -> impl Responder {
    let output = run_llama_inference_sync(&mut model.lock().unwrap(), &request).unwrap();
    web::Json(output)
}

#[derive(Deserialize)]
struct ArchiveRequest {
    url: String,
    html: String,
}

#[post("/api/archive")]
async fn archive(
    database: web::Data<Arc<Mutex<Database>>>,
    lru: web::Data<Arc<Mutex<EmbeddingsLruCache>>>,
    request: web::Json<ArchiveRequest>,
) -> impl Responder {
    println!("Embedded {}", request.html);

    EMBEDDINGS.with(|embeddings| {
        database
            .lock()
            .unwrap()
            .archive(&request.url, &request.html, embeddings, &lru);
    });

    println!("Archived {}", request.url);

    HttpResponse::NoContent().finish()
}

#[derive(Deserialize)]
struct GetRequest {
    search: String,
    k: usize,
}

#[post("/api/get")]
async fn get(
    database: web::Data<Arc<Mutex<Database>>>,
    lru: web::Data<Arc<Mutex<EmbeddingsLruCache>>>,
    request: web::Json<GetRequest>,
) -> impl Responder {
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

    let mut chunks_compressed = Vec::<SimilarChunkCompressed>::new();

    let output = EMBEDDINGS.with(|embeddings| unsafe {
        embeddings.get_embeddings(
            &[format!(
                "Represent this sentence for searching relevant passages: {}",
                request.search
            )],
            &lru,
        )
    });

    let database_lock = database.lock().unwrap();

    for (url, archive_obj) in database_lock.list_all() {
        for chunk in &archive_obj.chunks {
            let similarity = cosine_similarity(&output[0], &chunk.embeddings);
            let decompressed = decompress_bpe_zstd(&chunk.compressed).unwrap();
            let fulltext_similarity = bm25::normalized_bm25_score(&decompressed, &request.search);

            let combined_similarity = similarity * 0.7 + fulltext_similarity * 0.3;
            chunks_compressed.push(SimilarChunkCompressed {
                url: url.clone(),
                compressed: chunk.compressed.clone(),
                similarity: combined_similarity,
            });
        }
    }

    chunks_compressed.sort_by(|a, b| b.similarity.partial_cmp(&a.similarity).unwrap());

    let similar_chunks: Vec<SimilarChunk> = chunks_compressed
        .into_iter()
        .take(request.k)
        .map(|chunk| SimilarChunk {
            url: chunk.url,
            html: decompress_bpe_zstd(&chunk.compressed).unwrap(),
            similarity: chunk.similarity,
        })
        .collect();

    web::Json(GetResponse {
        embeddings: output[0].clone(),
        similar_chunks,
    })
}

#[get("/api/list_all")]
async fn list_all(database: web::Data<Arc<Mutex<Database>>>) -> impl Responder {
    #[derive(Serialize)]
    struct ResponseChunk {
        url: String,
        html: String,
        embeddings: Vec<f32>,
    }

    #[derive(Serialize)]
    struct ListAllResponse {
        chunks: Vec<ResponseChunk>,
    }

    let database_lock = database.lock().unwrap();

    let values: Vec<ResponseChunk> = database_lock
        .list_all()
        .into_iter()
        .flat_map(|(url, archive_obj)| {
            archive_obj
                .chunks
                .into_iter()
                .map(move |chunk| ResponseChunk {
                    url: url.clone(),
                    html: decompress_bpe_zstd(&chunk.compressed).unwrap(),
                    embeddings: chunk.embeddings,
                })
        })
        .collect();

    web::Json(ListAllResponse { chunks: values })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let database = Arc::new(Mutex::new(Database::new(
        &PathBuf::from_str("/Users/michael/.embed_server").unwrap(),
    )));

    let lru = Arc::new(Mutex::new(EmbeddingsLruCache::new(
        NonZeroUsize::new(1000).unwrap(),
    )));

    let model = Arc::new(Mutex::new(setup_llama_model().unwrap()));

    println!("Starting server on http://localhost:11434");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(database.clone()))
            .app_data(web::Data::new(lru.clone()))
            .app_data(web::Data::new(model.clone()))
            .service(embed)
            .service(completion)
            .service(archive)
            .service(get)
            .service(list_all)
    })
    .bind("localhost:11434")?
    .run()
    .await
}
