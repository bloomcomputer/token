import React, { useState } from "react";
import { ChevronDown, ChevronUp } from "lucide-react";

import Anthropic from "@anthropic-ai/sdk";
import { CohereClient } from "cohere-ai";

import type {
  TextBlock,
  TextDelta,
} from "@anthropic-ai/sdk/resources/messages.mjs";

import { Input } from "./ui/input";
import { Button } from "./ui/button";
import { Card, CardContent } from "./ui/card";
import { Skeleton } from "./ui/skeleton";
import { getPrompts, getRewritingPrompt } from "@browser/prompts";

const client = new Anthropic({
  dangerouslyAllowBrowser: true,
  apiKey:
    "REDACTED_ANTHROPIC_API_KEY",
});

const cohereClient = new CohereClient({
  token: "REDACTED_COHERE_API_KEY",
});

interface SimilarChunk {
  url: string;
  html: string;
  similarity: number;
}

interface ResponseType {
  embeddings: number[];
  similar_chunks: SimilarChunk[];
}

export function App() {
  const [query, setQuery] = useState("");
  const [rewrittenQueries, setRewrittenQueries] = useState<string[]>([]);
  const [isSearching, setIsSearching] = useState(false);
  const [searchResults, setSearchResults] = useState<SimilarChunk[]>([]);
  const [isGeneratingAnswer, setIsGeneratingAnswer] = useState(false);
  const [answer, setAnswer] = useState("");
  const [expandedResults, setExpandedResults] = useState<number[]>([]);

  const handleSearch = async () => {
    setIsSearching(true);
    setSearchResults([]);
    setAnswer("");
    setExpandedResults([]);

    // Rewrite queries.
    const rewritten_query = await client.messages.create({
      max_tokens: 1024,
      messages: [{ role: "user", content: getRewritingPrompt(query).user }],
      model: "claude-3-haiku-20240307",
      temperature: 0.3,
    });

    const queries: { queries: string[] } = JSON.parse(
      (rewritten_query.content[0] as TextBlock).text
        .split("<response>")
        .join("")
        .split("</response>")
        .join("")
    );

    setRewrittenQueries(queries.queries);

    const resultsDuplicated = (
      await Promise.all(
        [query, ...queries.queries].map(async (q) => {
          const res = await fetch("http://localhost:11434/api/get", {
            method: "POST",
            headers: {
              "Content-Type": "application/json",
            },
            body: JSON.stringify({ search: q, k: 20 }),
          });

          if (!res.ok) {
            console.error("Failed to fetch search results");
            return [];
          }

          const json: ResponseType = await res.json();
          return json.similar_chunks;
        })
      )
    )
      .flat()
      .filter((entry) => {
        // Remove any entries that have localhost.
        return !entry.url.includes("localhost");
      });

    // Combine and deduplicate search results.
    const namedSet = new Set<string>();
    const results: SimilarChunk[] = [];
    for (const result of resultsDuplicated) {
      if (!namedSet.has(result.url)) {
        namedSet.add(result.url);
        results.push(result);
      } else {
        const existing = results.find((r) => r.url === result.url);
        if (existing && result.similarity > existing.similarity) {
          existing.similarity = result.similarity;
        }
      }
    }

    // Sort by similarity so highest similarity is first.
    results.sort((a, b) => b.similarity - a.similarity);

    // Truncate to top 20.
    results.splice(20);

    // Set all similarities to 0.
    results.forEach((result) => {
      result.similarity = 0;
    });

    // Rerank using Cohere.
    const rerank = await cohereClient.rerank({
      documents: results.map((result) => ({
        url: result.url,
        text: result.html,
      })),
      query,
      topN: 6,
      model: "rerank-english-v3.0",
    });

    for (const doc of rerank.results) {
      results[doc.index].similarity = doc.relevanceScore;
    }

    // Sort by similarity so highest similarity is first.
    results.sort((a, b) => b.similarity - a.similarity);

    // Truncate to top 6.
    results.splice(6);

    setIsSearching(false);
    setSearchResults(results);

    setIsGeneratingAnswer(true);

    const prompts = getPrompts(results, query);
    const stream = await client.messages.create({
      max_tokens: 1024,
      system: prompts.system,
      messages: [{ role: "user", content: prompts.user }],
      model: "claude-3-5-sonnet-20240620",
      stream: true,
    });

    let accum = "";
    for await (const messageStreamEvent of stream) {
      if (messageStreamEvent.type === "content_block_start") {
        setIsGeneratingAnswer(false);

        accum += (messageStreamEvent.content_block as TextBlock).text;
        setAnswer(accum);
      }

      if (messageStreamEvent.type === "content_block_delta") {
        accum += (messageStreamEvent.delta as TextDelta).text;
        setAnswer(accum);
      }

      if (messageStreamEvent.type === "content_block_stop") {
        break;
      }
    }
  };

  const toggleExpand = (index: number) => {
    setExpandedResults((prev) =>
      prev.includes(index) ? prev.filter((i) => i !== index) : [...prev, index]
    );
  };

  return (
    <div className="max-w-2xl mx-auto p-4 space-y-4">
      <div className="flex space-x-2">
        <Input
          placeholder="Ask me anything..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          className="flex-grow"
        />
        <Button
          onClick={handleSearch}
          disabled={isSearching || isGeneratingAnswer}
        >
          Search
        </Button>
      </div>

      {isSearching && (
        <div className="space-y-2">
          <Skeleton className="h-4 w-full" />
          <Skeleton className="h-4 w-full" />
          <Skeleton className="h-4 w-3/4" />
        </div>
      )}

      {rewrittenQueries.length > 0 && (
        <Card>
          <CardContent className="pt-6">
            <h2 className="text-xl font-bold mb-2">Rewritten Queries</h2>
            {rewrittenQueries.map((query, index) => (
              <div key={index} className="mb-2">
                <h3 className="text-lg font-semibold text-blue-600">{query}</h3>
              </div>
            ))}
          </CardContent>
        </Card>
      )}

      {searchResults.length > 0 && (
        <Card>
          <CardContent className="pt-6">
            <h2 className="text-xl font-bold mb-2">Web Search Results</h2>
            {searchResults.map((result, index) => (
              <div key={index} className="mb-4">
                <div className="flex justify-between items-center">
                  <h3 className="text-lg font-semibold text-blue-600">
                    {result.url}
                  </h3>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => toggleExpand(index)}
                    className="p-0 h-auto"
                  >
                    {expandedResults.includes(index) ? (
                      <ChevronUp className="h-4 w-4" />
                    ) : (
                      <ChevronDown className="h-4 w-4" />
                    )}
                  </Button>
                </div>
                <p className="text-sm text-gray-600">{result.similarity}</p>
                {expandedResults.includes(index) && (
                  <div className="mt-2 p-2 bg-gray-100 rounded-md">
                    <p className="text-sm text-gray-800">{result.html}</p>
                  </div>
                )}
              </div>
            ))}
          </CardContent>
        </Card>
      )}

      {isGeneratingAnswer && (
        <Card>
          <CardContent className="pt-6">
            <h2 className="text-xl font-bold mb-2">Generating Answer...</h2>
            <div className="space-y-2">
              <Skeleton className="h-4 w-full" />
              <Skeleton className="h-4 w-full" />
              <Skeleton className="h-4 w-3/4" />
            </div>
          </CardContent>
        </Card>
      )}

      {answer && (
        <Card>
          <CardContent className="pt-6">
            <h2 className="text-xl font-bold mb-2">Answer</h2>
            <p className="text-sm text-gray-800">{answer}</p>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
