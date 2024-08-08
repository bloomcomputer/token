import localforage from "localforage";

import { idlHandler } from "./idl";
import { simpleHash } from "./service_worker/util/simple_hash";
import {
  compress_BPE_ZStd,
  decompress_BPE_ZStd,
} from "./service_worker/util/compress";
import { clusterSemanticChunker } from "./service_worker/chunking/cluster_semantic_chunker";
import { getOllamaEmbeddingText } from "./service_worker/services/ollama";

localforage.config({
  driver: localforage.INDEXEDDB,
  name: "smart-history",
  storeName: "store",
});

// ##############################
// TYPES
// ##############################

type StoreChunk = {
  embedding: Float32Array;
  chunk: Uint8Array;
};

type StoreItem = {
  version: 1;
  hash: string;
  chunks: StoreChunk[];
};

// ##############################
// HELPERS
// ##############################

async function createChunksFromHTML(
  // The store key is just the URI encoded URL.
  storeKey: string,
  html: string,
  signal: AbortSignal
): Promise<StoreChunk[]> {
  const sentences = await clusterSemanticChunker(html, (inputs) =>
    getOllamaEmbeddingText(inputs, signal)
  );

  const embeddings = await getOllamaEmbeddingText(
    sentences.map((sentence) => storeKey + "\n\n" + sentence),
    signal
  );

  const chunks: StoreChunk[] = [];
  for (let i = 0; i < sentences.length; i++) {
    chunks.push({
      embedding: new Float32Array(embeddings[i]),
      chunk: await compress_BPE_ZStd(sentences[i]),
    });
  }

  return chunks;
}

export async function getOrMigrateStoreItem(
  storeKey: string
): Promise<StoreItem & { version: 1 }> {
  const item = await localforage.getItem<StoreItem>(storeKey);
  if (!item) {
    throw new Error("Item not found");
  }

  return item as StoreItem & { version: 1 };
}

// ##############################
// MAIN
// ##############################

const abortControllers = new Map<string, AbortController>();
function getAbortController(storeKey: string) {
  const oldController = abortControllers.get(storeKey);
  if (oldController) {
    oldController.abort();
  }

  const newController = new AbortController();
  abortControllers.set(storeKey, newController);
  return newController;
}

idlHandler("STORE", async ({ url, html }) => {
  // Remove any tokens that would break the tokenizer.
  html = html.replaceAll(new RegExp("<\\|.*\\|>", "g"), "");

  const storeKey = encodeURIComponent(url);
  const hash = simpleHash(html);

  // If the store key exists, check the hash against the new hash.
  const existingItem = await localforage.getItem<StoreItem>(storeKey);
  if (existingItem?.hash === hash) {
    return;
  }

  // Otherwise, store the new item.
  const item: StoreItem = {
    version: 1,
    hash,
    chunks: await createChunksFromHTML(
      storeKey,
      html,
      getAbortController(storeKey).signal
    ),
  };

  await localforage.setItem(storeKey, item);
});

idlHandler("GET_ENTRIES", async () => {
  const entries: { url: string; html: string }[] = [];

  const keys = await localforage.keys();
  const items = await Promise.all(keys.map(getOrMigrateStoreItem));

  console.log(keys, items);

  for (const [i, key] of keys.entries()) {
    const item = items[i];
    const htmlChunks = await Promise.all(
      item.chunks.map(async (chunk) => {
        return decompress_BPE_ZStd(chunk.chunk);
      })
    );

    entries.push({ url: decodeURIComponent(key), html: htmlChunks.join(" ") });
  }

  return entries;
});
