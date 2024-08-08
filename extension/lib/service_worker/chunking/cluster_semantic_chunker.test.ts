/// <reference types="vitest/globals" />

import { clusterSemanticChunker } from "./cluster_semantic_chunker";
import { ANT_DESIGN } from "./__test__/fixtures";
import { getOllamaEmbeddingText } from "../services/ollama";

const abortController = new AbortController();

test("clusterSemanticChunker", async () => {
  expect(
    await clusterSemanticChunker(ANT_DESIGN, (input) =>
      getOllamaEmbeddingText(input, abortController.signal)
    )
  ).toMatchSnapshot();
});
