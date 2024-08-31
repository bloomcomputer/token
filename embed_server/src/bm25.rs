use std::collections::HashMap;

pub fn normalized_bm25_score(document: &str, query: &str) -> f32 {
    // BM25 parameters
    let k1 = 1.2;
    let b = 0.75;

    // Tokenize document and query
    let doc_tokens: Vec<&str> = document.split_whitespace().collect();
    let query_tokens: Vec<&str> = query.split_whitespace().collect();

    // Calculate document length and average document length
    let doc_len = doc_tokens.len() as f32;
    let avg_doc_len = doc_len; // Assuming we only have one document

    // Count term frequencies
    let mut term_freq: HashMap<&str, f32> = HashMap::new();
    for token in &doc_tokens {
        *term_freq.entry(token).or_insert(0.0) += 1.0;
    }

    // Calculate IDF for query terms (simplified as we have only one document)
    let idf: HashMap<&str, f32> = query_tokens.iter().map(|&term| (term, 1.0)).collect();

    // Calculate BM25 score
    let mut score = 0.0;
    for term in query_tokens.iter() {
        if let Some(&tf) = term_freq.get(term) {
            let idf = idf.get(term).unwrap_or(&0.0);
            let numerator = tf * (k1 + 1.0);
            let denominator = tf + k1 * (1.0 - b + b * doc_len / avg_doc_len);
            score += idf * numerator / denominator;
        }
    }

    // Normalize score to 0...1 range
    // This is a simple normalization; you might want to adjust based on your specific use case
    let max_possible_score = query_tokens.len() as f32; // Assuming perfect match for all query terms
    let normalized_score = score / max_possible_score;

    normalized_score.clamp(0.0, 1.0)
}
