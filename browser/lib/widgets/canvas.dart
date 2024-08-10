part of browser;

class Canvas extends StatefulWidget {
  const Canvas({super.key});

  @override
  State<Canvas> createState() => _CanvasState();
}

class _CanvasState extends State<Canvas> {
  Size origin = Size(0, 0);
  DateTime? lastUpdateTime;

  List<TabData> tabs = [];
  TabData? tempTab = null;

  bool isTrackpad = false;
  Offset? dragStart;

  @override
  Widget build(BuildContext context) {
    final mediaSize = MediaQuery.of(context).size;

    final renderedTabs = [...tabs, if (tempTab != null) tempTab!].map((tab) {
      return Positioned(
        key: Key(tab.hashCode.toString()),
        left: tab.left - origin.width,
        top: tab.top - origin.height,
        child: ResizableTab(
          width: tab.width.abs(),
          height: tab.height.abs(),
          onResize: (newWidth, newHeight) {
            setState(() {
              tab.width = newWidth;
              tab.height = newHeight;
            });
          },
          onMove: (dx, dy) {
            setState(() {
              tab.left += dx;
              tab.top += dy;
            });
          },
        ),
      );
    });

    return Scaffold(
      body: GestureDetector(
        onPanStart: (details) {
          if (details.kind == PointerDeviceKind.trackpad) {
            setState(() {
              isTrackpad = true;
            });
          }

          if (details.kind == PointerDeviceKind.mouse) {
            setState(() {
              dragStart = details.localPosition;
            });
          }
        },
        onPanUpdate: (details) {
          if (isTrackpad) {
            setState(() {
              origin = Size(
                Math.max(origin.width - details.delta.dx, 0),
                Math.max(origin.height - details.delta.dy, 0),
              );
            });
            return;
          }

          if (dragStart == null) {
            return;
          }

          final dragEnd = details.localPosition;
          setState(() {
            // Create a temporary box to show the current drag area
            tempTab = TabData(
              left: dragStart!.dx + origin.width,
              top: dragStart!.dy + origin.height,
              width: dragEnd.dx - dragStart!.dx,
              height: dragEnd.dy - dragStart!.dy,
            );
          });
        },
        onPanEnd: (details) {
          if (isTrackpad) {
            setState(() {
              isTrackpad = false;
            });
          }

          if (dragStart == null) {
            return;
          }

          final dragEnd = details.localPosition;
          setState(() {
            // Add the final box when pan ends
            tabs = [
              ...tabs,
              TabData(
                left: dragStart!.dx + origin.width,
                top: dragStart!.dy + origin.height,
                width: dragEnd.dx - dragStart!.dx,
                height: dragEnd.dy - dragStart!.dy,
              )
            ];
            tempTab = null;
            dragStart = null;
          });
        },
        child: Stack(
          children: [
            Container(
              width: mediaSize.width,
              height: mediaSize.height,
              color: Colors.grey[200],
            ),
            ...renderedTabs
          ],
        ),
      ),
    );
  }
}
