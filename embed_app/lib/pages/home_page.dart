part of token;

class HomePage extends StatefulWidget {
  const HomePage({super.key});

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final TextEditingController _controller = TextEditingController();

  bool _loading = false;
  List<SimilarChunk> _chunks = [];
  String _answer = '';

  bool get hasAnswerView =>
      _loading || _chunks.isNotEmpty || _answer.isNotEmpty;

  _handleSubmit() async {
    setState(() {
      _loading = true;
      _chunks = [];
      _answer = '';
    });

    try {
      final query = _controller.text;
      final rewrittenQueries = await getRewrittenQueries(query);
      rewrittenQueries.add(query);

      // Spooky action at a distance?
      // This will fail: the rest will succeed.
      // flutter: SocketException: Write failed (OS Error: Broken pipe, errno = 32), address = localhost, port = 55274
      rewrittenQueries.insert(0, query);

      List<SimilarChunk> chunks = [];
      for (final rewrittenQuery in rewrittenQueries) {
        final res = await getApiSimilarChunks(rewrittenQuery, /* k: */ 10);
        chunks.addAll(res);
      }

      // Sort by similarity score, descending.
      chunks.sort((a, b) => -b.similarity.compareTo(a.similarity));

      // Only take the top 10.
      chunks = chunks.take(10).toList();
      setState(() {
        _chunks = chunks;
      });

      final answerRes = await inferenceCompletion(
        getAskMessageInferenceRequest(chunks, query),
      );

      print(answerRes);

      setState(() {
        _answer = answerRes;
        _loading = false;
      });
    } catch (e) {
      print(e);
      setState(() {
        _loading = false;
        _chunks = [];
        _answer = '';
      });
    }
  }

  Widget _buildTextInput(BuildContext context) {
    return HBox(
      style: Style(
          $box.padding(11),
          $box.color(const Color(0xFF1E1E1E)),
          $box.borderRadius.all(13),
          $box.border
              .all(color: const Color(0xFFFFFFFF).withAlpha(25), width: 0.5),
          $box.shadows([
            BoxShadow(
              offset: const Offset(0, 2),
              blurRadius: 4,
              color: const Color(0xFF000000).withAlpha(12),
            ),
            BoxShadow(
              offset: const Offset(0, 0),
              blurRadius: 4,
              color: const Color(0xFF000000).withAlpha(12),
            ),
          ])),
      children: [
        Expanded(
          child: MacosTextField.borderless(
            controller: _controller,
            style: const TextStyle(
              fontSize: 15,
            ),
            placeholder: 'Ask about anything you’ve read…',
            onSubmitted: (_) {
              _handleSubmit();
            },
          ),
        ),
        PushButton(
          controlSize: ControlSize.large,
          child: const Text('  Ask  '),
          onPressed: () {
            _handleSubmit();
          },
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    return VBox(
      style: Style(
        $box.padding(20),
        $box.color(MacosTheme.of(context).canvasColor),
      ),
      children: [
        const Spacer(),
        if (hasAnswerView)
          AnswerView(
            loading: _loading,
            chunks: _chunks,
            answer: _answer,
          ),
        if (!hasAnswerView) const EmptyAnswerView(),
        const Spacer(),
        _buildTextInput(context)
      ],
    );
  }
}
