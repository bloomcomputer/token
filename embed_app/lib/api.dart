import 'dart:io';
import 'dart:convert';

import 'package:embed_app/types.dart';

HttpClient client = HttpClient();

Future<List<SimilarChunk>> getApiSimilarChunks(String query, int k) async {
  try {
    final request =
        await client.postUrl(Uri.parse("http://localhost:11434/api/get"));
    request.headers.set('Content-Type', 'application/json; charset=utf-8');

    final body = jsonEncode({'search': query, 'k': k});
    request.write(body);

    await request.flush(); // Make sure the data is flushed to the stream

    final response = await request.close();
    final responseBody = await response.transform(utf8.decoder).join();

    final json = jsonDecode(responseBody);

    final results = (json['similar_chunks'] as List)
        .map((e) => SimilarChunk.fromJson(e))
        .toList();

    return results;
  } catch (e) {
    print(e);
    return [];
  }
}

class InferenceRequest {
  final String? system;
  final String user;
  final String? assistant;

  InferenceRequest({
    this.system,
    required this.user,
    this.assistant,
  });

  Map<String, dynamic> toJson() {
    return {
      'system': system,
      'user': user,
      'assistant': assistant,
    };
  }
}

Future<String> inferenceCompletion(InferenceRequest body) async {
  final request =
      await client.postUrl(Uri.parse("http://localhost:11434/api/completion"));
  request.headers.set('Content-Type', 'application/json; charset=utf-8');
  request.write(jsonEncode(body.toJson()));
  await request.flush();

  final response = await request.close();
  final responseBody = await response.transform(utf8.decoder).join();

  final json = jsonDecode(responseBody);
  return json[0] as String;
}
