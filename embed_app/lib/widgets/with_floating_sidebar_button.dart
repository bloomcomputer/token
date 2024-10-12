part of token;

class WithFloatingSidebarButtonModel extends ChangeNotifier {
  // Just a counter that monotonically increases.
  // If it overflows, that's fine. We only check for {n-1} == n to toggle the sidebar.
  int count = 0;

  void increment() {
    count++;
    notifyListeners();
  }
}

class WithFloatingSidebarButton extends StatefulWidget {
  final Widget window;

  const WithFloatingSidebarButton({
    super.key,
    required this.window,
  });

  @override
  State<WithFloatingSidebarButton> createState() =>
      _WithFloatingSidebarButtonState();
}

class _WithFloatingSidebarButtonState extends State<WithFloatingSidebarButton> {
  final model = WithFloatingSidebarButtonModel();

  @override
  Widget build(BuildContext context) {
    return Stack(children: [
      ChangeNotifierProvider.value(
        value: model,
        child: widget.window,
      ),
      Positioned(
        top: 8.0,
        left: 90.0,
        child: MacosTooltip(
          message: 'Toggle sidebar',
          useMousePosition: false,
          child: MacosIconButton(
            icon: MacosIcon(
              CupertinoIcons.sidebar_left,
              color: MacosTheme.brightnessOf(context).resolve(
                const Color.fromRGBO(0, 0, 0, 0.5),
                const Color.fromRGBO(255, 255, 255, 0.5),
              ),
              size: 19.0,
            ),
            boxConstraints: const BoxConstraints(
              minHeight: 19,
              minWidth: 19,
            ),
            onPressed: () => model.increment(),
          ),
        ),
      ),
    ]);
  }
}

class WithFloatingSidebarButtonInner extends StatefulWidget {
  final Widget child;

  const WithFloatingSidebarButtonInner({
    super.key,
    required this.child,
  });

  @override
  State<WithFloatingSidebarButtonInner> createState() =>
      _WithFloatingSidebarButtonInnerState();
}

class _WithFloatingSidebarButtonInnerState
    extends State<WithFloatingSidebarButtonInner> {
  late int _lastSidebarButtonCount = -1;

  @override
  Widget build(BuildContext context) {
    final sidebarButton = Provider.of<WithFloatingSidebarButtonModel>(context);
    // When the sidebar button updates, the sidebar will toggle.
    if (sidebarButton.count != _lastSidebarButtonCount) {
      // Next frame.
      WidgetsBinding.instance.addPostFrameCallback((_) {
        _lastSidebarButtonCount = sidebarButton.count;
        MacosWindowScope.of(context).toggleSidebar();
      });
    }

    return widget.child;
  }
}
