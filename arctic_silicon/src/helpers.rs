use std::simd::{num::SimdFloat, Simd};

pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    assert_eq!(len, b.len(), "Vectors must be the same length");

    const LANES: usize = 4;

    // Initialize accumulators for dot product and magnitudes.
    let mut dot_product = Simd::<f32, LANES>::splat(0.0);
    let mut magnitude_a = Simd::<f32, LANES>::splat(0.0);
    let mut magnitude_b = Simd::<f32, LANES>::splat(0.0);

    let chunks = len / LANES;

    for i in 0..chunks {
        let idx = i * LANES;
        let a_chunk = Simd::<f32, LANES>::from_slice(&a[idx..idx + LANES]);
        let b_chunk = Simd::<f32, LANES>::from_slice(&b[idx..idx + LANES]);

        dot_product += a_chunk * b_chunk;
        magnitude_a += a_chunk * a_chunk;
        magnitude_b += b_chunk * b_chunk;
    }

    // Reduce the accumulators to scalars.
    let mut dot_sum = dot_product.reduce_sum();
    let mut magnitude_a_sum = magnitude_a.reduce_sum();
    let mut magnitude_b_sum = magnitude_b.reduce_sum();

    // Handle any remaining elements that didn't fit into a SIMD chunk.
    let remaining = len % LANES;
    if remaining > 0 {
        let idx = chunks * LANES;
        let a_rem = &a[idx..];
        let b_rem = &b[idx..];

        for (&a_i, &b_i) in a_rem.iter().zip(b_rem.iter()) {
            dot_sum += a_i * b_i;
            magnitude_a_sum += a_i * a_i;
            magnitude_b_sum += b_i * b_i;
        }
    }

    // Calculate the cosine similarity.
    dot_sum / (magnitude_a_sum.sqrt() * magnitude_b_sum.sqrt())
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
