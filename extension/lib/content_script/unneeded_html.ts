/**
 * Cleans up the HTML in a crude way.
 *
 * TODO:
 * - Inline all styles of text elements, for font-size etc...
 * - Extract text content from svg elements.
 */
export function removeUnneededHTML(html: string): string {
  const parser = new DOMParser();
  const document = parser.parseFromString(html, "text/html");

  // Inline styles of all text elements.
  for (const element of Array.from(document.querySelectorAll("*"))) {
    // FIXME: Add text node properties.
    element.removeAttribute("style");

    const { tagName } = element;
    const REMOVE_TAG_NAMES = new Set([
      "script",
      "style",
      "img",
      "picture",
      "svg",
      "link",
      "input",
    ]);

    if (REMOVE_TAG_NAMES.has(tagName.toLowerCase())) {
      element.remove();
      continue;
    }

    // Remove unneeded tags.
    element.removeAttribute("class");
    element.removeAttribute("id");
    element.removeAttribute("role");
    element.removeAttribute("tabindex");
    element.removeAttribute("style");

    // Remove all data attributes.
    for (const attr of element.getAttributeNames()) {
      if (attr.startsWith("data-") || attr.startsWith("aria-")) {
        element.removeAttribute(attr);
      }
    }
  }

  // In a DFS manner, collapse all single child elements.
  // i.e. <div><div><div>text</div></div></div> -> <div>text</div>
  const stack = [document.body];
  while (stack.length) {
    const element = stack.pop()!;

    const nodeNameAllowed = new Set(["DIV", "SPAN", "P"]);

    // If any of these nodes are empty, remove them.
    if (
      element.childNodes.length === 0 &&
      nodeNameAllowed.has(element.nodeName)
    ) {
      element.remove();
      continue;
    }

    if (element.childNodes.length === 1) {
      const child = element.childNodes[0];
      // If their tag names are the same, collapse them.
      if (
        nodeNameAllowed.has(element.nodeName) &&
        nodeNameAllowed.has(child.nodeName)
      ) {
        element.innerHTML = (child as HTMLElement).innerHTML;
        stack.push(element);
        continue;
      }
    }

    for (const child of Array.from(element.childNodes)) {
      stack.push(child as HTMLElement);
    }
  }

  return document.documentElement.outerHTML;
}
