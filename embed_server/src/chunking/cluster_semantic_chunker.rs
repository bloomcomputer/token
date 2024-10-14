// This script is adapted from Chroma AI:
// https://github.com/brandonstarxel/chunking_evaluation/blob/main/chunking_evaluation/chunking/cluster_semantic_chunker.py
//
// License: MIT License

use nalgebra::{DMatrix, DVector};

use super::recursive_token_chunker;

fn _get_similarity_matrix<F>(sentences: &[String], mut embeddings_func: F) -> DMatrix<f32>
where
    F: FnMut(&[String]) -> Vec<Vec<f32>>,
{
    let n = sentences.len();
    let embeddings = embeddings_func(sentences);
    let embedding_matrix = DMatrix::from_fn(n, embeddings[0].len(), |i, j| embeddings[i][j]);
    let transposed = embedding_matrix.transpose();

    embedding_matrix * transposed
}

fn _calculate_mean_upper_triangle(matrix: &DMatrix<f32>) -> f32 {
    let n = matrix.nrows();
    let mut sum = 0.0;
    let mut count = 0;

    for i in 0..n {
        for j in (i + 1)..n {
            sum += matrix[(i, j)];
            count += 1;
        }
    }

    sum / count as f32
}

fn _calculate_reward(matrix: &DMatrix<f32>, start: usize, end: usize) -> f32 {
    let mut sum = 0.0;
    for i in start..=end {
        for j in start..=end {
            sum += matrix[(i, j)];
        }
    }
    sum
}

fn _optimal_segmentation(
    matrix: &mut DMatrix<f32>,
    max_cluster_size: usize,
) -> Vec<(usize, usize)> {
    let n = matrix.nrows();
    let mean_value = _calculate_mean_upper_triangle(matrix);

    // Normalize the matrix
    for i in 0..n {
        for j in 0..n {
            if i != j {
                matrix[(i, j)] -= mean_value;
            } else {
                matrix[(i, j)] = 0.0;
            }
        }
    }

    let mut dp = DVector::zeros(n);
    let mut segmentation = vec![0; n];

    for i in 0..n {
        for size in 1..=max_cluster_size {
            if i + 1 >= size {
                let start = i + 1 - size;
                let reward = _calculate_reward(matrix, start, i);
                let adjusted_reward = if start > 0 {
                    reward + dp[start - 1]
                } else {
                    reward
                };
                if adjusted_reward > dp[i] {
                    dp[i] = adjusted_reward;
                    segmentation[i] = start;
                }
            }
        }
    }

    let mut clusters = Vec::new();
    let mut i = n - 1;
    loop {
        let start = segmentation[i];
        clusters.push((start, i));
        if start == 0 {
            break;
        }
        i = start - 1;
    }

    clusters.reverse();
    clusters
}

pub fn cluster_semantic_chunker<F>(
    text: &str,
    embeddings_func: F,
    max_cluster_size: Option<usize>,
) -> Vec<String>
where
    F: FnMut(&[String]) -> Vec<Vec<f32>>,
{
    let max_cluster_size = max_cluster_size.unwrap_or(8);

    let sentences = recursive_token_chunker(text, None, None);
    if sentences.is_empty() {
        return vec![];
    }

    let mut similarity_matrix = _get_similarity_matrix(&sentences, embeddings_func);

    let clusters = _optimal_segmentation(&mut similarity_matrix, max_cluster_size);

    let mut chunks = Vec::new();
    for (start, end) in clusters {
        chunks.push(sentences[start..=end].join(" "));
    }
    chunks
}
