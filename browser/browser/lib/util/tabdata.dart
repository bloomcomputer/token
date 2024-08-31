part of browser;

class TabData {
  final GlobalKey key;
  double width;
  double height;

  TabData({
    required this.width,
    required this.height,
  }) : key = GlobalKey();
}
