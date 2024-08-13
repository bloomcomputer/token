library browser;

import 'dart:ui';
import 'dart:math' as Math;

import 'package:flutter/cupertino.dart';
import 'package:mix/mix.dart';

import 'package:flutter_inline_webview_macos/flutter_inline_webview_macos/flutter_inline_webview_macos.dart';
import 'package:flutter_inline_webview_macos/flutter_inline_webview_macos/types.dart';

part 'widgets/canvas.dart';
part 'widgets/resizable_tab.dart';
part 'widgets/search_bar.dart';

part 'util/tabdata.dart';

void main() {
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return CupertinoApp(
      title: 'Bloom',
      theme: CupertinoThemeData(),
      home: const Canvas(),
    );
  }
}

/// Rectangles need some sort of fill in order to be rendered. This is a
/// transparent color that can be used for that purpose.
Color _kTransparent = CupertinoColors.systemBackground.withAlpha(10);
