library token;

import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart' show ThemeMode;

import 'package:anthropic_sdk_dart/anthropic_sdk_dart.dart';
import 'package:macos_ui/macos_ui.dart';
import 'package:provider/provider.dart';
import 'package:mix/mix.dart';

import 'package:embed_app/types.dart';
import 'package:embed_app/prompts.dart';
import 'package:embed_app/api.dart';

part 'widgets/with_floating_sidebar_button.dart';
part 'widgets/pill_button.dart';
part 'widgets/answer_view.dart';
part 'widgets/empty_answer_view.dart';

part 'pages/home_page.dart';
part 'pages/history_page.dart';
part 'pages/preferences_page.dart';

final anthropicClient = AnthropicClient(
  apiKey:
      "REDACTED_ANTHROPIC_API_KEY",
);

/// This method initializes macos_window_utils and styles the window.
Future<void> _configureMacosWindowUtils() async {
  const config = MacosWindowUtilsConfig();
  await config.apply();
}

Future<void> main() async {
  await _configureMacosWindowUtils();
  runApp(const App());
}

class App extends StatelessWidget {
  const App({super.key});

  // This widget is the root of your application.
  @override
  Widget build(BuildContext context) {
    return MacosApp(
      title: 'embed_app',
      theme: MacosThemeData.light(),
      darkTheme: MacosThemeData.dark(),
      themeMode: ThemeMode.system,
      home: const MainView(),
      debugShowCheckedModeBanner: false,
    );
  }
}

class MainView extends StatefulWidget {
  const MainView({super.key});

  @override
  State<MainView> createState() => _MainViewState();
}

class _MainViewState extends State<MainView> {
  @override
  Widget build(BuildContext context) {
    return PlatformMenuBar(
      menus: const [
        PlatformMenu(
          label: 'EmbedApp',
          menus: [
            PlatformProvidedMenuItem(
              type: PlatformProvidedMenuItemType.about,
            ),
            PlatformProvidedMenuItem(
              type: PlatformProvidedMenuItemType.quit,
            ),
          ],
        ),
      ],
      child: WithFloatingSidebarButton(
        window: MacosWindow(
          sidebar: Sidebar(
            minWidth: 200,
            builder: (context, scrollController) => Container(),
          ),
          child: const WithFloatingSidebarButtonInner(child: HomePage()),
        ),
      ),
    );
  }
}
