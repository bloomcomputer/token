import { LRUMap } from "lru_map";
import { z } from "zod";
import { compareFunc } from "../util/sort";

const ollamaResponseSchema = z.object({
  model: z.string(),
  embeddings: z.number().array().array(),
});

const embeddingCache = new LRUMap<string, number[]>(10000);

// https://github.com/ollama/ollama/blob/main/docs/api.md#generate-embeddings
export async function getOllamaEmbeddingText(
  input: string[],
  signal: AbortSignal
): Promise<number[][]> {
  // Check the cache first.
  const filteredInput: { index: number; text: string }[] = [];
  const cachedEmbeddings: { index: number; embedding: number[] }[] = [];
  for (let i = 0; i < input.length; i++) {
    const text = input[i];
    const embedding = embeddingCache.get(text);
    if (embedding) {
      cachedEmbeddings.push({ index: i, embedding });
    } else {
      filteredInput.push({ index: i, text });
    }
  }

  const res = await fetch("http://localhost:11434/api/embed", {
    method: "POST",
    signal,
    headers: {
      "Content-Type": "application/json",
    },
    body: JSON.stringify({
      model: "all-minilm",
      input: filteredInput.map((input) => input.text),
    }),
  });

  if (!res.ok) {
    throw new Error(`Failed to fetch Ollama embeddings: ${res.statusText}`);
  }

  const json = await res.json();
  const data = ollamaResponseSchema.parse(json);

  // Cache the embeddings.
  for (let i = 0; i < filteredInput.length; i++) {
    embeddingCache.set(filteredInput[i].text, data.embeddings[i]);
  }

  // Reorder the embeddings.
  const entries = [
    ...cachedEmbeddings,
    ...filteredInput.map((filteredInput, i) => ({
      index: filteredInput.index,
      embedding: data.embeddings[i],
    })),
  ].sort((a, b) => compareFunc(a.index, b.index));

  return entries.map((entry) => entry.embedding);
}
