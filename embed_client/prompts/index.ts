export interface SimilarChunk {
  url: string;
  html: string;
  similarity: number;
}

const SYSTEM_PROMPT = (chunks: SimilarChunk[]) =>
  `
You are an expert research assistant and helpful AI tool in a user’s browser.

As a user bookmarks web pages, these pages are sorted and added to a user’s personal search engine. You will be given relevant chunks as pairs of (url, broken HTML).

Then, given a user query, respond in a way that is: factual, helpful, extrapolates user intent.

You should be terse in your answers and not use external knowledge.

DO NOT hallucinate or make up information not available in the chunks. If a chunks URL doesn’t seem relevant, for instance: if a user asks for shopping, but the URL is for an algorithm, don’t include information from it.

# Chunks

${chunks
  .map(
    (chunk, i) => `
## Chunk ${i + 1}

URL: ${chunk.url}
Content:
\`\`\`html
${chunk.html.replaceAll(chunk.url, "")}
\`\`\`
`
  )
  .join("\n\n")}
`.trim();

const USER_PROMPT = (query: string) => `
# Task

This is the user’s query:
\`\`\`
${query}
\`\`\`

Respond using only relevant information from the chunks. Do not respond with HTML, use Markdown and references at the end of paragraphs (i.e. [1][3], etc...)

Do not use the word chunks in your response--it is a technical term and not user-friendly.

\`\`\`markdown
`;

export function getPrompts(
  chunks: SimilarChunk[],
  query: string
): { system: string; user: string } {
  return {
    system: SYSTEM_PROMPT(chunks),
    user: USER_PROMPT(query),
  };
}
