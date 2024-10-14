import { LRUMap } from "lru_map";

import { idlHandler } from "./idl";

// ##############################
// HELPERS
// ##############################

const abortControllers = new Map<string, AbortController>();

// This function gets an AbortController for a given store key.
function getAbortController(storeKey: string) {
  const oldController = abortControllers.get(storeKey);
  oldController?.abort();

  const newController = new AbortController();
  abortControllers.set(storeKey, newController);
  return newController;
}

// ##############################
// MAIN
// ##############################

// Add a small URL cache.
const urlCache = new LRUMap<string, string>(100);

idlHandler("STORE", async ({ url, html, title, description }) => {
  // Check if the URL is already in the cache.
  if (urlCache.get(url) === html) {
    return;
  }
  urlCache.set(url, html);

  // FIXME: Move to server.
  // Remove any tokens that would break the tokenizer.
  html = html.replaceAll(new RegExp("<\\|.*\\|>", "g"), "");

  const controller = getAbortController(url);
  const response = await fetch(`http://localhost:11434/api/archive`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
    },
    body: JSON.stringify({ url, html, title, description }),
    signal: controller.signal,
  });

  if (!response.ok) {
    throw new Error(
      `Failed to store ${url}: ${response.status} ${response.statusText}`
    );
  }

  await response.text();
});
