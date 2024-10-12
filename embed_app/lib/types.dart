class SimilarChunk {
  final String url;
  final String html;
  final double similarity;

  SimilarChunk({
    required this.url,
    required this.html,
    required this.similarity,
  });

  factory SimilarChunk.fromJson(Map<String, dynamic> json) {
    return SimilarChunk(
      url: json['url'],
      html: json['html'],
      similarity: json['similarity'],
    );
  }
}
