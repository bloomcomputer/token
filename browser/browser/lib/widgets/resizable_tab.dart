part of browser;

class ResizableTab extends StatelessWidget {
  final TabData data;

  final Function(double, double) onResize;
  final Function(double, double) onMove;

  const ResizableTab({
    super.key,
    required this.data,
    required this.onResize,
    required this.onMove,
  });

  @override
  Widget build(BuildContext context) {
    final width = data.width;
    final height = data.height;

    final containerStyle = Style(
      $box.width(width),
      $box.height(height),
      $box.shadows(<BoxShadow>[
        BoxShadow(
          color: CupertinoColors.black.withAlpha((0.04 * 255).floor()),
          offset: Offset(0, 0),
          blurRadius: 8,
          spreadRadius: 2,
        ),
        BoxShadow(
          color: CupertinoColors.black.withAlpha((0.08 * 255).floor()),
          offset: Offset(0, 0),
          blurRadius: 2,
          spreadRadius: 1,
        ),
      ]),
      $box.shape.continuousRectangle(
        borderRadius: BorderRadius.all(Radius.circular(9.0)),
      ),
    );

    final headerStyle = Style(
      $box.width(width),
      $box.height(35),
      $box.color(Color.fromRGBO(45, 45, 45, 0.95)),
      $box.borderDirectional
          .bottom(width: 1.0, color: CupertinoColors.white.withAlpha(25)),
      $box.borderRadiusDirectional.top(9),
    );

    return FlexBox(style: containerStyle, direction: Axis.vertical, children: [
      GestureDetector(
        onPanUpdate: (details) {
          onMove(details.delta.dx, details.delta.dy);
        },
        child: Box(style: headerStyle),
      ),
      ZBox(children: [
        InlineWebViewMacOs(
          key: data.key,
          width: width.floorToDouble(),
          height: height.floorToDouble() - 35,
          onWebViewCreated: (controller) {
            print('WebView created');
            controller
                .loadUrl(
                    urlRequest:
                        URLRequest(url: Uri.parse('https://google.com/')))
                .then((_) {
              print('WebView loaded');
            });
          },
        ),
        Positioned(
          right: 0,
          bottom: 0,
          child: GestureDetector(
            onPanUpdate: (details) {
              onResize(
                width + details.delta.dx,
                height + 2 * details.delta.dy,
              );
            },
            child: Container(
              width: 20,
              height: 20,
              color: _kTransparent,
            ),
          ),
        ),
      ])
    ]);
  }
}
