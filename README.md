# token

> **Archived experiment.** This is an early, local-first RAG prototype for automatically archiving and searching your browser history on Apple Silicon. Expect rough edges.

## Layout

```text
embed_server     Local Rust server (LMDB, semantic chunking, Core ML embeddings, Metal Llama 3.2)
embed_extension  Chrome extension that extracts and archives visited pages
embed_app        macOS Flutter desktop client for querying archived pages
embed_playground Script for testing HTML extraction locally against saved HTML files
api_routes       Bruno API collection for hitting embed_server endpoints
```

Embeddings run via [`arctic_ane`](https://github.com/mbullington/arctic_ane) (Rust Core ML bindings for Snowflake Arctic Embed on the Apple Neural Engine).

## Running `embed_server`

Requires macOS on Apple Silicon and **Rust nightly** (for `portable_simd` in `arctic_ane`).

1. Build the compiled Core ML model (`.mlmodelc`) following the instructions in [`mbullington/arctic_ane`](https://github.com/mbullington/arctic_ane).
2. Download a Llama 3.2 GGUF model (e.g. `Llama-3.2-1B-Instruct-Q4_K_S.gguf`).
3. Configure paths via environment variables and start the server:

```sh
ARCTIC_MODEL_PATH=/path/to/SnowflakeArcticEmbed.mlmodelc \
LLAMA_MODEL_PATH=/path/to/Llama-3.2-1B-Instruct-Q4_K_S.gguf \
cargo +nightly run --release -p embed_server
```

Optional environment variables:
- `TOKEN_DB_PATH` — LMDB database directory (defaults to `~/.embed_server`)
- `TOKEN_BACKFILL_DIR` — JSON directory for `GET /api/archive_backfill` (defaults to `embed_playground/output`)
