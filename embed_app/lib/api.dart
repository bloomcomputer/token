import 'dart:io';
import 'dart:convert';

import 'package:embed_app/types.dart';

HttpClient client = HttpClient();

Future<List<SimilarChunk>> getApiSimilarChunks(String query, int k) async {
  final request =
      await client.postUrl(Uri.parse("http://localhost:11434/api/get"));
  request.headers.set('content-type', 'application/json');
  request.write(jsonEncode({'search': query, 'k': k}));

  final response = await request.close();
  final responseBody = await response.transform(utf8.decoder).join();

  final json = jsonDecode(responseBody);

  return (json['similar_chunks'] as List)
      .map((e) => SimilarChunk.fromJson(e))
      .toList();
}
