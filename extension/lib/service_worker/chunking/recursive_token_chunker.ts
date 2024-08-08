// This script is adapted from the LangChain package, developed by LangChain AI.
// Original code can be found at:
// https://github.com/langchain-ai/langchain/blob/master/libs/text-splitters/langchain_text_splitters/character.py
//
// Modifications made by Chroma AI:
// https://github.com/brandonstarxel/chunking_evaluation/blob/main/chunking_evaluation/chunking/recursive_token_chunker.py
//
// License: MIT License

function mergeSplits(goodSplits: string[], chunkSize: number): string[] {
  const mergedTexts: string[] = [];
  let mergedText = goodSplits[0];

  for (let i = 1; i < goodSplits.length; i++) {
    if (mergedText.length + goodSplits[i].length <= chunkSize) {
      mergedText += goodSplits[i];
    } else {
      mergedTexts.push(mergedText);
      mergedText = goodSplits[i];
    }
  }

  mergedTexts.push(mergedText);
  return mergedTexts;
}

export function recursiveTokenChunker(
  text: string,
  separators: string[] = ["\n\n", "\n", ">", "?", "!", " ", ""],
  chunkSize: number = 400
): string[] {
  const finalChunks: string[] = [];

  // Get appropriate separator to use.
  let separator = separators[separators.length - 1];
  let newSeparators: string[] = [];
  for (const [i, _s] of separators.entries()) {
    if (text.includes(_s)) {
      separator = _s;
      newSeparators = separators.slice(i + 1);
      break;
    }
  }

  const splits = text.split(separator).filter((s) => s.trim());
  // Add back the separator between each split.
  for (let i = splits.length - 1; i > 0; i--) {
    splits.splice(i, 0, separator);
  }

  const goodSplits: string[] = [];
  for (const s of splits) {
    if (s.length < chunkSize) {
      goodSplits.push(s);
    } else {
      if (goodSplits.length) {
        const mergedText = mergeSplits(goodSplits, chunkSize);
        finalChunks.push(...mergedText);
      } else if (!newSeparators.length) {
        finalChunks.push(s);
      } else {
        const otherChunks = recursiveTokenChunker(s, newSeparators, chunkSize);
        finalChunks.push(...otherChunks);
      }
    }
  }

  if (goodSplits.length) {
    const mergedText = mergeSplits(goodSplits, chunkSize);
    finalChunks.push(...mergedText);
  }

  return finalChunks;
}
