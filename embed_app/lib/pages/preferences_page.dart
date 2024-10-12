part of token;

class PreferencesPage extends StatefulWidget {
  const PreferencesPage({super.key});

  @override
  State<PreferencesPage> createState() => _PreferencesPageState();
}

class _PreferencesPageState extends State<PreferencesPage> {
  @override
  Widget build(BuildContext context) {
    return MacosScaffold(
      toolBar: const ToolBar(
        title: Text('Preferences'),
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
