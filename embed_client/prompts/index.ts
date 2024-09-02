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

export function getRewritingPrompt(query: string): { user: string } {
  return {
    user: `
You are tasked with rewriting a user's query into a list of 3 search queries for a personal search engine. Your goal is to create search queries that will help find relevant information in the user's personal data.

Follow these guidelines when generating the search queries:
1. Include keywords from the original query
2. Add names of popular apps or services that might be relevant to the task
3. Use variations of the original query to cover different possible phrasings
4. Keep the queries concise and focused

Here are two examples to illustrate the process:

Example 1:
Original query: "what are my todos"
Generated queries:
1. "todo list tasks"
2. "todoist"
3. "due today"

Example 2:
Original query: "what is my address"
Generated queries:
1. "shipping address"
2. "mailing address"
3. "my location is at"

If a user asks for something like an air fryer, you might substitute "air fryer" with hallucinated names like "Philips 3000 Series Airfryer".

Your output should be in JSON format, with the three generated queries as an array of strings.

The user's query is:
<user_query>
${query}
</user_query>

Based on this query, generate 3 search queries following the guidelines above. Provide your response in the following format:

<response>
{
  "queries": [
    "first search query",
    "second search query",
    "third search query"
  ]
}
</response>
`.trim(),
  };
}

export function getPrompts(
  chunks: SimilarChunk[],
  query: string
): { system: string; user: string } {
  return {
    system: SYSTEM_PROMPT(chunks),
    user: USER_PROMPT(query),
  };
}
