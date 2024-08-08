// After some experiments, the best compression ratio I found for HTML is:
// - cl100k_base BPE encoding
// - zstd compression

import { ZstdInit, ZstdSimple } from "@oneidentity/zstd-js/asm";
import { getEncoding } from "js-tiktoken";

// This will throw a runtime error if we don't de-duplicate.
let init = false;
async function initCompress() {
  if (!init) {
    await ZstdInit();
    init = true;
  }
}

export async function compress_BPE_ZStd(input: string): Promise<Uint8Array> {
  const CL100K_BASE = getEncoding("cl100k_base");
  const encoded = CL100K_BASE.encode(input);

  await initCompress();
  return ZstdSimple.compress(new Uint8Array(new Uint32Array(encoded).buffer));
}

export async function decompress_BPE_ZStd(input: Uint8Array): Promise<string> {
  await initCompress();
  const decoded = ZstdSimple.decompress(input);

  const CL100K_BASE = getEncoding("cl100k_base");
  const utf8 = CL100K_BASE.decode([...new Uint32Array(decoded.buffer)]);

  return utf8;
}
