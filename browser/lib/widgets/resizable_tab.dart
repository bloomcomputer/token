part of browser;

class ResizableTab extends StatefulWidget {
  final double width;
  final double height;
  final Function(double, double) onResize;
  final Function(double, double) onMove;

  const ResizableTab({
    super.key,
    required this.width,
    required this.height,
    required this.onResize,
    required this.onMove,
  });

  @override
  State<ResizableTab> createState() => _ResizableTabState();
}

class _ResizableTabState extends State<ResizableTab> {
  late double width;
  late double height;

  @override
  void initState() {
    super.initState();
    width = widget.width;
    height = widget.height;
  }

  @override
  Widget build(BuildContext context) {
    return Stack(
      children: [
        Container(
          width: width,
          height: height,
          decoration: BoxDecoration(
            border: Border.all(color: Colors.blue, width: 2),
          ),
        ),
        Positioned(
          left: 0,
          top: 0,
          right: 0,
          child: GestureDetector(
            onPanUpdate: (details) {
              widget.onMove(details.delta.dx, details.delta.dy);
            },
            child: Container(
              height: 20,
              color: Colors.blue,
            ),
          ),
        ),
        Positioned(
          right: 0,
          bottom: 0,
          child: GestureDetector(
            onPanUpdate: (details) {
              setState(() {
                width += details.delta.dx;
                height += details.delta.dy;
                widget.onResize(width, height);
              });
            },
            child: Container(
              width: 20,
              height: 20,
              color: Colors.blue,
            ),
          ),
        ),
      ],
    );
  }
}
