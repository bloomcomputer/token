library browser;

import 'dart:ui';
import 'dart:math' as Math;

import 'package:flutter/material.dart';
import 'package:flutter/src/rendering/viewport_offset.dart';

part 'widgets/canvas.dart';
part 'widgets/resizable_tab.dart';

part 'util/tabdata.dart';

void main() {
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: '2D Canvas',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: Colors.blue),
        useMaterial3: true,
      ),
      home: const Canvas(),
    );
  }
}
