part of token;

class AnswerView extends StatelessWidget {
  final bool loading;
  final List<SimilarChunk> chunks;
  final String answer;

  const AnswerView({
    super.key,
    required this.loading,
    required this.chunks,
    required this.answer,
  });

  @override
  Widget build(BuildContext context) {
    return const Placeholder();
  }
}
