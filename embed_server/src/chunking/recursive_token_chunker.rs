// This script is adapted from the LangChain package, developed by LangChain AI.
// Original code can be found at:
// https://github.com/langchain-ai/langchain/blob/master/libs/text-splitters/langchain_text_splitters/character.py
//
// Modifications made by Chroma AI:
// https://github.com/brandonstarxel/chunking_evaluation/blob/main/chunking_evaluation/chunking/recursive_token_chunker.py
//
// License: MIT License

fn merge_splits(good_splits: &[String], chunk_size: usize) -> Vec<String> {
    let mut merged_texts = Vec::new();
    let mut merged_text = good_splits[0].clone();

    for split in &good_splits[1..] {
        if merged_text.len() + split.len() <= chunk_size {
            merged_text.push_str(split);
        } else {
            merged_texts.push(merged_text);
            merged_text = split.to_string();
        }
    }

    merged_texts.push(merged_text);
    merged_texts
}

pub fn recursive_token_chunker(
    text: &str,
    separators: Option<&[&str]>,
    chunk_size: Option<usize>,
) -> Vec<String> {
    let separators = separators.unwrap_or(&[">", "\n\n", "\n", "?", "!", " ", ""]);
    let chunk_size = chunk_size.unwrap_or(400);

    let mut final_chunks = Vec::new();

    // Get appropriate separator to use
    let (separator, new_separators) = separators
        .iter()
        .enumerate()
        .find(|(_, &s)| text.contains(s))
        .map(|(i, &s)| (s, &separators[i + 1..]))
        .unwrap_or((separators.last().unwrap(), &[]));

    let mut splits = text
        .split(separator)
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .collect::<Vec<String>>();

    if splits.is_empty() {
        return vec![];
    }

    // For each split except the last, add the separator back.
    for i in 0..splits.len() - 1 {
        splits[i].push_str(separator);
    }

    let mut good_splits = Vec::new();
    for s in splits {
        if s.len() < chunk_size {
            good_splits.push(s.to_string());
        } else {
            if !good_splits.is_empty() {
                let merged_text = merge_splits(&good_splits, chunk_size);
                final_chunks.extend(merged_text);
                good_splits.clear();
            }

            if new_separators.is_empty() {
                final_chunks.push(s.to_string());
            } else {
                let other_chunks =
                    recursive_token_chunker(&s, Some(new_separators), Some(chunk_size));
                final_chunks.extend(other_chunks);
            }
        }
    }

    if !good_splits.is_empty() {
        let merged_text = merge_splits(&good_splits, chunk_size);
        final_chunks.extend(merged_text);
    }

    final_chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunks_snapshot() {
        // Chunks, when added together, should equal the original text.
        let text = include_str!("../../test_data/https%3A%2F%2Ffast.com%2F.html");
        let chunks = recursive_token_chunker(text, None, None);

        insta::assert_debug_snapshot!(chunks);
    }
}
