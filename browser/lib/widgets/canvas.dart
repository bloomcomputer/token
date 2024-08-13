part of browser;

class Canvas extends StatefulWidget {
  const Canvas({super.key});

  @override
  State<Canvas> createState() => _CanvasState();
}

class _CanvasState extends State<Canvas> {
  List<TabData> tabs = [];

  @override
  Widget build(BuildContext context) {
    final tabViews = tabs.map((tab) {
      return Box(
        style: Style(
          $box.margin.right(20),
        ),
        child: ResizableTab(
          data: tab,
          onResize: (newWidth, newHeight) {
            setState(() {
              tab.width = newWidth;
              tab.height = newHeight;
            });
          },
          onMove: (dx, dy) {
            // TODO
          },
        ),
      );
    }).toList();

    final list = CustomScrollView(
      scrollDirection: Axis.horizontal,
      slivers: [
        SliverToBoxAdapter(
          child: FlexBox(
            direction: Axis.horizontal,
            style: Style(
              $flex.crossAxisAlignment.center(),
              $box.padding.horizontal(100),
            ),
            children: tabViews,
          ),
        ),
      ],
    );

    return ZBox(children: [
      Box(
        style: Style($box.padding.top(30), $box.padding.bottom(15)),
        child: ScrollConfiguration(
          behavior: ScrollConfiguration.of(context).copyWith(
            scrollbars: false,
            pointerAxisModifiers: Set(),
          ),
          child: list,
        ),
      ),
      GestureDetector(
        onTap: () {
          setState(() {
            tabs.add(TabData(width: 800, height: 600));
          });
        },
        child: Align(
          alignment: Alignment.centerLeft,
          child: Box(
            style: Style(
              $box.margin.left(20),
              $box.width(40),
              $box.height(40),
              $box.borderRadius(25.0),
              $box.color(CupertinoColors.white.withAlpha((0.8 * 255).round())),
            ),
          ),
        ),
      ),
    ]);
  }
}
