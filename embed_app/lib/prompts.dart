import 'package:embed_app/api.dart';
import 'package:embed_app/types.dart';

InferenceRequest getRewrittenQueriesInferenceRequest(String query) {
  return InferenceRequest(
    system: """
Rewrite a question into 3 search queries for a search engine that will find relevant information in user's personal data
1. Include concepts from original query
2. Add names of popular apps that might be on task
4. Concise and focused

DO NOT CREATE QUESTIONS create search queries

Here are two examples
Example 1 "what are my todos"
```json
["todo list tasks", "todoist", "due today"]
```
Example 2 "what is my address"
```json
["shipping address", "mailing address", "my location is at"]
```
Guess names of products ex "air fryer" may have a response "Philips 3000 Series Airfryer".
""",
    user: """
User query
```
$query
```
Fill this out following the guidelines
```json
["first search query", "second search query", "third search query"]
```
""",
    assistant: "```json\n[\"",
    stopSequence: "```",
    temperature: 0.6,
    maxTokens: 1024,
  );
}

Future<List<String>> getRewrittenQueries(String query) async {
  final res =
      await inferenceCompletion(getRewrittenQueriesInferenceRequest(query));
  return res.replaceAll("```json", "").replaceAll("”", "\"").trim().split(",");
}

InferenceRequest getAskMessageInferenceRequest(
    List<SimilarChunk> chunks, String query) {
  return InferenceRequest(
    system: """
You are an expert assistant. The user gave you access to their personal data in broken HTML.
Please respond to the user query to: factual, helpful, extrapolate user intent. be like google but for personal data
Never tell the user you need more information. They cannot respond
DO NOT use HTML
DO NOT use the word "chunks" in response
# Chunks
${chunks.map((SimilarChunk chunk) => """
## Chunk ${chunks.indexOf(chunk) + 1}
URL ${chunk.url}
Content
```
${chunk.html.replaceAll(chunk.url, "").trim()}
```
""".trim()).join("")}
""",
    user: query,
    assistant: "",
    maxTokens: 1024,
    temperature: 0.6,
  );
}
