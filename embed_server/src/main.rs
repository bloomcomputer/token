use rouille::router;
use rouille::Request;
use rouille::Response;

use serde::{Deserialize, Serialize};

use inference::InferenceModel;

mod coreml;
mod inference;

thread_local! {
    static MODEL: InferenceModel = InferenceModel::load(
        "/Users/michael/Projects/smart-history/embed_server/model/SnowflakeArcticEmbed.mlmodelc/"
            .into(),
    )
    .unwrap();
}

#[derive(Deserialize)]
struct EmbeddingRequest {
    input: Vec<String>,
}

#[derive(Serialize)]
struct EmbeddingResponse {
    embeddings: Vec<Vec<f32>>,
}

fn main() {
    println!("Starting server on http://localhost:11434");

    rouille::start_server("localhost:11434", move |request: &Request| {
        router!(request,
            (POST) (/api/embed) => {
                MODEL.with(|model| {
                    let data = request.data().expect("Failed to read request body");
                    let embedding_request: EmbeddingRequest = serde_json::from_reader(data).expect("Failed to parse JSON");
                    let mut embeddings: Vec<Vec<f32>> = vec![];

                    for input in embedding_request.input {
                        let output = unsafe { model.predict_with_text(&input) };
                        match output {
                            Ok(output) => embeddings.push(output.pooler_output),
                            Err(e) => println!("Error: {:?} {:?}", input, e),
                        }
                    }

                    Response::json(&EmbeddingResponse {
                        embeddings,
                    })
                })
            },
            _ => Response::empty_404()
        )
    });
}
