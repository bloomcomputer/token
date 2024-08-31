import React, { useState } from "react";
import { ChevronDown, ChevronUp } from "lucide-react";

import Anthropic from "@anthropic-ai/sdk";
import type {
  TextBlock,
  TextDelta,
} from "@anthropic-ai/sdk/resources/messages.mjs";

import { Input } from "./ui/input";
import { Button } from "./ui/button";
import { Card, CardContent } from "./ui/card";
import { Skeleton } from "./ui/skeleton";
import { getPrompts } from "@browser/prompts";

const client = new Anthropic({
  dangerouslyAllowBrowser: true,
  apiKey:
    "REDACTED_ANTHROPIC_API_KEY",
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

    const res = await fetch("http://localhost:11434/api/get", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ search: query, k: 6 }),
    });

    if (!res.ok) {
      console.error("Failed to fetch search results");
      setIsSearching(false);
      return;
    }

    const json: ResponseType = await res.json();
    setIsSearching(false);
    setSearchResults(json.similar_chunks);

    setIsGeneratingAnswer(true);

    const prompts = getPrompts(json.similar_chunks, query);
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

        console.log(messageStreamEvent.content_block);
        accum += (messageStreamEvent.content_block as TextBlock).text;
        setAnswer(accum);
      }

      if (messageStreamEvent.type === "content_block_delta") {
        console.log(messageStreamEvent);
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
