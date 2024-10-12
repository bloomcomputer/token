part of token;

class PillButton extends StatelessWidget {
  final IconData icon;
  final Widget label;
  final VoidCallback onPressed;

  const PillButton({
    super.key,
    required this.icon,
    required this.label,
    required this.onPressed,
  });

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: onPressed,
      child: HBox(
        style: Style(
          $box.color(const Color(0xFFFFFFFF).withAlpha(25)),
          $box.padding.vertical(5),
          $box.padding.left(10),
          $box.padding.right(13),
          $box.borderRadius.all(7),
          $flex.gap(3),
        ),
        children: [
          MacosIcon(
            icon,
            color: MacosTheme.brightnessOf(context).resolve(
              const Color.fromRGBO(0, 0, 0, 0.5),
              const Color.fromRGBO(255, 255, 255, 0.5),
            ),
            size: 17.0,
          ),
          label,
        ],
      ),
    );
  }
}
