/// <reference types="vitest/globals" />

import { recursiveTokenChunker } from "./recursive_token_chunker";
import { ANT_DESIGN } from "./__test__/fixtures";

test("recursiveTokenChunker", () => {
  expect(recursiveTokenChunker(ANT_DESIGN)).toMatchSnapshot();
});
