type GraphNode =
  | {
      type: "ELEMENT";
      tagName: string;
      children: GraphNode[];
    }
  | {
      type: "TEXT";
      text: string;
    };

type GraphNodeOfType<T extends GraphNode["type"]> = Extract<
  GraphNode,
  { type: T }
>;

/**
 * Extracts an embeddable version of the HTML.
 * This is constructed as a graph, and then simplified.
 */
export function extractHTML(bodyElement: HTMLBodyElement): string {
  // Step 1:
  // Traverse the DOM in DFS order, constructing the graph.
  // Ignore SVG nodes.

  let graph: GraphNode = { type: "ELEMENT", tagName: "body", children: [] };
  function iterate(node: Node, parent: GraphNode): GraphNode | null {
    if (node.nodeType === Node.TEXT_NODE) {
      if (!node.textContent || !node.textContent.trim()) {
        return null;
      }

      // TODO: Add computed text styles.
      return {
        type: "TEXT",
        text: node.textContent
          .trim()
          .replaceAll(/\s+/g, " ")
          .replaceAll("\n", " "),
      };
    }

    if (node.nodeType === Node.ELEMENT_NODE) {
      // Prune node trees with no text content.
      if (node instanceof HTMLElement && !node.innerText.trim()) {
        return null;
      }
      // Prune SVG nodes.
      if (node instanceof SVGElement) {
        return null;
      }
      // Prune script nodes.
      if (node instanceof HTMLScriptElement) {
        return null;
      }
      // Prune style nodes.
      if (node instanceof HTMLStyleElement) {
        return null;
      }

      const element = node as Element;
      const tagName = element.tagName.toLowerCase();
      const children: GraphNode[] = [];

      for (const child of Array.from(element.childNodes)) {
        const childNode = iterate(child, parent);
        if (childNode) {
          children.push(childNode);
        }
      }

      return {
        type: "ELEMENT",
        tagName,
        children,
      };
    }

    return null;
  }

  for (const child of Array.from(bodyElement.childNodes)) {
    const childNode = iterate(child, graph);
    if (childNode) {
      graph.children.push(childNode);
    }
  }

  // Step 2:
  // Trim the graph by removing unnecessary nodes.
  // Deeply nested nodes (i.e. div -> span -> div -> span) are flattened.
  function simplify(node: GraphNode): GraphNode {
    if (node.type === "ELEMENT") {
      if (node.children.length === 1 && node.children[0].type === "ELEMENT") {
        return simplify(node.children[0]);
      }

      return {
        ...node,
        children: node.children.map(simplify),
      };
    }

    return node;
  }
  graph = simplify(graph);

  // Step 3:
  // Serialize the graph into an HTML-ish format.
  function serialize(node: GraphNode): string {
    if (node.type === "ELEMENT") {
      // Clump <span> & <a> tags together.
      if (
        (node.tagName === "span" || node.tagName === "a") &&
        node.children.every((child) => child.type === "TEXT")
      ) {
        return node.children.map(serialize).join(" ");
      }

      // If for some reason the node has no children, return an empty string.
      if (node.children.length === 0) {
        return "";
      }

      const children = node.children.map(serialize).join(" ");
      // Treat everything as div.
      return `{${children}}`;
    }

    if (node.type === "TEXT") {
      return node.text;
    }

    return "";
  }

  // Step 4: Get the title and prepend it.
  const title = document.title;
  const str = (graph as GraphNodeOfType<"ELEMENT">).children
    .map(serialize)
    .join("\n");

  return `<title>${title}</title>\n${str}`;
}
