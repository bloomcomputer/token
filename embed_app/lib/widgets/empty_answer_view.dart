part of token;

class EmptyAnswerView extends StatelessWidget {
  const EmptyAnswerView({super.key});

  @override
  Widget build(BuildContext context) {
    goToHistoryPage() {
      Navigator.of(context).push<void>(
        CupertinoPageRoute(
          builder: (context) => const HistoryPage(),
        ),
      );
    }

    goToPreferencesPage() {
      Navigator.of(context).push<void>(
        CupertinoPageRoute(
          builder: (context) => const PreferencesPage(),
        ),
      );
    }

    return VBox(
      style: Style(
        $flex.gap(13),
      ),
      children: [
        const Text(
          'Token',
          style: TextStyle(
            fontSize: 17,
            fontWeight: FontWeight.w600,
          ),
        ),
        HBox(
          style: Style(
            $flex.gap(7),
            $flex.mainAxisAlignment.center(),
          ),
          children: [
            PillButton(
              icon: CupertinoIcons.clock,
              label: const Text('History'),
              onPressed: goToHistoryPage,
            ),
            PillButton(
              icon: CupertinoIcons.gear,
              label: const Text('Preferences'),
              onPressed: goToPreferencesPage,
            ),
          ],
        )
      ],
    );
  }
}
