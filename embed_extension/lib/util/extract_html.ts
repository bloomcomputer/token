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

const OVERALL_DISCARD_XPATH = `.//*[self::div or self::item or self::list
          or self::p or self::section or self::span][
  contains(translate(@id, "F","f"), "footer") or contains(translate(@class, "F","f"), "footer")
  or contains(@id, "related") or contains(@class, "elated") or
  contains(@id|@class, "viral") or
  starts-with(@id|@class, "shar") or
  contains(@class, "share-") or
  contains(translate(@id, "S", "s"), "share") or
  contains(@id|@class, "social") or contains(@class, "sociable") or
  contains(@id|@class, "syndication") or
  starts-with(@id, "jp-") or starts-with(@id, "dpsp-content") or
  contains(@class, "embedded") or contains(@class, "embed") or
  contains(@id|@class, "newsletter") or
  contains(@class, "subnav") or
  contains(@id|@class, "cookie") or
  contains(@id|@class, "tags") or contains(@class, "tag-list") or
  contains(@id|@class, "sidebar") or
  contains(@id|@class, "banner") or contains(@class, "bar") or
  contains(@class, "meta") or contains(@id, "menu") or contains(@class, "menu") or
  contains(translate(@id, "N", "n"), "nav") or contains(translate(@role, "N", "n"), "nav")
  or starts-with(@class, "nav") or contains(@class, "avigation") or
  contains(@class, "navbar") or contains(@class, "navbox") or starts-with(@class, "post-nav")
  or contains(@id|@class, "breadcrumb") or
  contains(@id|@class, "bread-crumb") or
  contains(@id|@class, "author") or
  contains(translate(@class, "B", "b"), "byline")
  or contains(@class, "rating") or contains(@class, "widget") or
  contains(@class, "attachment") or contains(@class, "timestamp") or
  contains(@class, "user-info") or contains(@class, "user-profile") or
  contains(@class, "-ad-") or contains(@class, "-icon")
  or contains(@class, "article-infos") or
  contains(@class, "nfoline")
  or contains(@data-component, "MostPopularStories")
  or contains(@class, "outbrain") or contains(@class, "taboola")
  or contains(@class, "criteo") or contains(@class, "options") or contains(@class, "expand")
  or contains(@class, "consent") or contains(@class, "modal-content")
  or contains(@class, " ad ") or contains(@class, "permission")
  or contains(@class, "next-") or contains(@class, "-stories")
  or contains(@class, "most-popular") or contains(@class, "mol-factbox")
  or starts-with(@class, "ZendeskForm") or contains(@id|@class, "message-container")
  or contains(@class, "yin") or contains(@class, "zlylin")
  or contains(@class, "xg1") or contains(@id, "bmdh")
  or contains(@class, "slide") or contains(@class, "viewport")
  or @data-lp-replacement-content
  or contains(@id, "premium") or contains(@class, "overlay")
  or contains(@class, "paid-content") or contains(@class, "paidcontent")
  or contains(@class, "obfuscated") or contains(@class, "blurred")]`;

/**
 * Extracts an embeddable version of the HTML.
 * This is constructed as a graph, and then simplified.
 */
export function extractHTML(bodyElement: HTMLBodyElement): string {
  // Step 0: Get all nodes that should be discarded.
  const discardNodes: Node[] = [];
  const discardResult = bodyElement.ownerDocument.evaluate(
    OVERALL_DISCARD_XPATH,
    bodyElement,
    null,
    XPathResult.ORDERED_NODE_ITERATOR_TYPE,
    null
  );
  while (true) {
    const node = discardResult.iterateNext();
    if (!node) {
      break;
    }
    discardNodes.push(node);
  }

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
      // Prune nodes that should be discarded.
      if (discardNodes.includes(node)) {
        return null;
      }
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
      return `<${node.tagName}>${children}</${node.tagName}>`;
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
