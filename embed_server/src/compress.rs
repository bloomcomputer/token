use std::{io::Cursor, str::FromStr};

use lazy_static::lazy_static;
use thiserror::Error;

use tokenizers::Tokenizer;

lazy_static! {
    static ref tokenizer: Tokenizer =
        Tokenizer::from_str(include_str!("./tokenizers/tokenizer_cl100k_base.json"))
            .expect("Failed to load tokenizer");
}

#[derive(Error, Debug)]
pub enum CompressError {
    #[error("Error tokenizing text")]
    TokenizerError(tokenizers::Error),
    #[error("Error compressing data")]
    IOError(std::io::Error),
}

// After some experiments, the best compression ratio I found for HTML is:
// - cl100k_base BPE encoding
// - zstd compression

pub fn compress_bpe_zstd(input: &str) -> Result<Vec<u8>, CompressError> {
    let encoding = tokenizer
        .encode(input, true)
        .map_err(CompressError::TokenizerError)?;

    let ids = encoding
        .get_ids()
        .iter()
        .flat_map(|&num| num.to_le_bytes())
        .collect::<Vec<u8>>();

    zstd::stream::encode_all(Cursor::new(ids), 0).map_err(CompressError::IOError)
}

pub fn decompress_bpe_zstd(input: &[u8]) -> Result<String, CompressError> {
    let ids = zstd::stream::decode_all(input).map_err(CompressError::IOError)?;

    let mut bytes = vec![];
    for chunk in ids.chunks_exact(4) {
        let num = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        bytes.push(num);
    }

    tokenizer
        .decode(&bytes, true)
        .map_err(CompressError::TokenizerError)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compress_decompress() {
        let text = include_str!("../test_data/https%3A%2F%2Ffast.com%2F.html");
        let compressed = compress_bpe_zstd(text).unwrap();
        let decompressed = decompress_bpe_zstd(&compressed).unwrap();
        assert_eq!(text, decompressed);
    }
}
