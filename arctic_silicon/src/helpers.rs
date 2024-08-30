pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    // Calculate the dot product.
    let dot_product = a.iter().zip(b.iter()).map(|(a, b)| a * b).sum::<f32>();

    // Calculate the magnitudes.
    let magnitude_a = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let magnitude_b = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    // Calculate the cosine similarity.
    dot_product / (magnitude_a * magnitude_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![4.0, 5.0, 6.0];

        assert_eq!(cosine_similarity(&a, &b), 0.9746318);
    }
}
