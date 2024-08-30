# M0: Too slow

The embed model still doesn't work on the ANE, but that's ok given the consistency issues I had with quantization.

Short term:
- [X] Swap out model for Snowflake `-xs`, limit tokens to `384`.
- [ ] Rewrite `embeddings` to be the same as `SnowflakeEmbed`.
- [ ] Get rid of all the `unwrap` in `database.rs`.
- [ ] Add concept of `AbortSignal` to Rust.
- [X] Rewrite `removeUnneededHTML`—there's still way too much garbage.

# M1: Now it works!

This is around adding RAG & a data visualization app (in Flutter, of course).

- [ ] Make Flutter Web dashboard
- [ ] Add vector indexing
- [ ] Don't hardcode a path for the mlmodelc

# M2: Share it with Keeyen

At this stage, we'll want to hook up the RAG to Claude 3.5 Turbo, and package the app in a way where Keeyen could use it.

- [ ] Package it in "app" form.

# M3: Create web browser?

# Out of scope / worth noting

- [ ] Way too many `unwrap`, learn how to properly error handle in Rust.
- [ ] Swap out JSON for Taro encoding
- [ ] Make Snowflake run optimized on ANE.