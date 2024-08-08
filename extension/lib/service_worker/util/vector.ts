export function cosineSimilarity(a: number[], b: number[]): number {
  const dotProduct = a.reduce((acc, val, i) => acc + val * b[i], 0);
  const normA = Math.sqrt(a.reduce((acc, val) => acc + val ** 2, 0));
  const normB = Math.sqrt(b.reduce((acc, val) => acc + val ** 2, 0));
  return dotProduct / (normA * normB);
}

export function matmul(a: number[][], b: number[][]): number[][] {
  const aNumRows = a.length;
  const aNumCols = a[0].length;
  const bNumCols = b[0].length;
  const result = new Array(aNumRows);
  for (let r = 0; r < aNumRows; r++) {
    result[r] = new Array(bNumCols);
    for (let c = 0; c < bNumCols; c++) {
      result[r][c] = 0;
      for (let i = 0; i < aNumCols; i++) {
        result[r][c] += a[r][i] * b[i][c];
      }
    }
  }
  return result;
}

export function transpose(matrix: number[][]): number[][] {
  return matrix[0].map((_, i) => matrix.map((row) => row[i]));
}
