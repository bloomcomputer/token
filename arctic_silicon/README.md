# `arctic_silicon`

`arctic_silicon` is a port of Snowflake's [Arctic Embed](https://github.com/Snowflake-Labs/arctic-embed) text retrival models to Apple Neural Engine (ANE).

It is also a **Rust library** to run model inference using CoreML. It works on Apple Silicon as well as semi-recent iOS devices.

`snowflake-arctic-embed-s` is the current model in use, which boasts impressive performance against prior embedding models.

From their website:

| Model Name                                                         | MTEB Retrieval Score (NDCG @ 10) |
| ------------------------------------------------------------------ | -------------------------------- |
| [snowflake-arctic-embed-s](https://huggingface.co/Snowflake/snowflake-arctic-embed-s/) | 51.98                            |
| bge-small-en-v1.5                                                  | 51.68                            |
| Cohere-embed-english-light-v3.0                                    | 51.34                            |
| text-embedding-3-small                                             | 51.08                            |
| e5-small-v2                                                        | 49.04                            |

