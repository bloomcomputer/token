// This script is adapted from Chroma AI:
// https://github.com/brandonstarxel/chunking_evaluation/blob/main/chunking_evaluation/chunking/cluster_semantic_chunker.py
//
// License: MIT License

import { matmul, transpose } from "../util/vector";
import { recursiveTokenChunker } from "./recursive_token_chunker";

export type ClusterEmbeddingsFunction = (
  texts: string[]
) => Promise<number[][]>;

async function _getSimilarityMatrix(
  sentences: string[],
  embeddingsFunc: ClusterEmbeddingsFunction
): Promise<number[][]> {
  const BATCH_SIZE = 500;
  const N = sentences.length;

  const embeddingMatrix: number[][] = [];

  for (let i = 0; i < N; i += BATCH_SIZE) {
    const batch = sentences.slice(i, i + BATCH_SIZE);
    const embeddings = await embeddingsFunc(batch);

    embeddingMatrix.push(...embeddings);
  }

  const similarityMatrix = matmul(embeddingMatrix, transpose(embeddingMatrix));
  return similarityMatrix;
}

function _calculateMeanUpperTriangle(matrix: number[][]): number {
  let sum = 0;
  let count = 0;
  const n = matrix.length;
  for (let i = 0; i < n; i++) {
    for (let j = i + 1; j < n; j++) {
      sum += matrix[i][j];
      count++;
    }
  }
  return sum / count;
}

function _calculateReward(
  matrix: number[][],
  start: number,
  end: number
): number {
  let sum = 0;
  for (let i = start; i <= end; i++) {
    for (let j = start; j <= end; j++) {
      sum += matrix[i][j];
    }
  }
  return sum;
}

function _optimalSegmentation(matrix: number[][], maxClusterSize: number) {
  const n = matrix.length;
  const meanValue = _calculateMeanUpperTriangle(matrix);

  // Normalize the matrix
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < n; j++) {
      if (i !== j) {
        // Not on ther diagonal.
        matrix[i][j] -= meanValue;
      } else {
        // Set diagonal to 0 to avoid trivial solutions.
        matrix[i][j] = 0;
      }
    }
  }

  const dp: number[] = new Array(n).fill(0);
  const segmentation: number[] = new Array(n).fill(0);

  for (let i = 0; i < n; i++) {
    for (let size = 1; size <= maxClusterSize; size++) {
      if (i - size + 1 >= 0) {
        const reward = _calculateReward(matrix, i - size + 1, i);
        let adjustedReward = reward;
        if (i - size >= 0) {
          adjustedReward += dp[i - size];
        }
        if (adjustedReward > dp[i]) {
          dp[i] = adjustedReward;
          segmentation[i] = i - size + 1;
        }
      }
    }
  }

  const clusters: [start: number, end: number][] = [];
  let i = n - 1;
  while (i >= 0) {
    const start = segmentation[i];
    clusters.push([start, i]);
    i = start - 1;
  }

  return clusters.reverse();
}

export async function clusterSemanticChunker(
  text: string,
  embeddingsFunc: ClusterEmbeddingsFunction,
  maxClusterSize: number = 4
): Promise<string[]> {
  const sentences = recursiveTokenChunker(text);
  const similarityMatrix = await _getSimilarityMatrix(
    sentences,
    embeddingsFunc
  );

  const clusters = _optimalSegmentation(similarityMatrix, maxClusterSize);
  const chunks: string[] = [];
  for (const [start, end] of clusters) {
    chunks.push(sentences.slice(start, end + 1).join(" "));
  }

  return chunks;
}
