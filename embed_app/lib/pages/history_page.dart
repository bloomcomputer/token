part of token;

class HistoryPage extends StatefulWidget {
  const HistoryPage({super.key});

  @override
  State<HistoryPage> createState() => _HistoryPageState();
}

class _HistoryPageState extends State<HistoryPage> {
  @override
  Widget build(BuildContext context) {
    return MacosScaffold(
      toolBar: const ToolBar(
        title: Text('History'),
      ),
      children: [
        ContentArea(
          builder: (context, _) {
            return Center(
              child: PushButton(
                controlSize: ControlSize.regular,
                child: const Text('Go Back'),
                onPressed: () {
                  Navigator.of(context).maybePop();
                },
              ),
            );
          },
        ),
      ],
    );
  }
}
