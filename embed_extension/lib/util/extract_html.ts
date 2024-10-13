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

function shouldDiscard(element: HTMLElement) {
  const discardClasses = [
    "footer",
    "related",
    "viral",
    "share",
    "social",
    "syndication",
    "jp-",
    "dpsp-content",
    "embedded",
    "embed",
    "newsletter",
    "subnav",
    "cookie",
    "tags",
    "sidebar",
    "banner",
    "meta",
    "menu",
    "nav",
    "navigation",
    "navbar",
    "navbox",
    "post-nav",
    "breadcrumb",
    "bread-crumb",
    "author",
    "byline",
    "rating",
    "widget",
    "attachment",
    "timestamp",
    "user-info",
    "user-profile",
    "-ad-",
    "-icon",
    "article-infos",
    "nfoline",
    "MostPopularStories",
    "outbrain",
    "taboola",
    "criteo",
    "options",
    "expand",
    "consent",
    "modal-content",
    " ad ",
    "permission",
    "next-",
    "-stories",
    "most-popular",
    "mol-factbox",
    "ZendeskForm",
    "message-container",
    "yin",
    "zlylin",
    "xg1",
    "bmdh",
    "slide",
    "viewport",
    "data-lp-replacement-content",
    "premium",
    "overlay",
    "paid-content",
    "paidcontent",
    "obfuscated",
    "blurred",
  ];

  if (discardClasses.some((cls) => element.classList?.contains(cls))) {
    return true;
  }

  return false;
}

/**
 * Extracts an embeddable version of the HTML.
 * This is constructed as a graph, and then simplified.
 */
export function extractHTML(
  title: string,
  bodyElement: HTMLBodyElement
): string {
  // Step 1:
  // Traverse the DOM in DFS order, constructing the graph.
  // Ignore SVG nodes.

  let graph: GraphNode = { type: "ELEMENT", tagName: "body", children: [] };
  function iterate(node: Node, parent: GraphNode): GraphNode | null {
    if (shouldDiscard(node as HTMLElement)) {
      return null;
    }

    if (node.nodeType === /* TEXT_NODE */ 3) {
      if (!node.textContent || !node.textContent.trim()) {
        return null;
      }

      return {
        type: "TEXT",
        text: node.textContent
          .trim()
          .replaceAll(/\s+/g, " ")
          .replaceAll("\n", " "),
      };
    }

    if (node.nodeType === /* ELEMENT_NODE */ 1) {
      const element = node as Element;
      const TAGS_TO_REMOVE = [
        "HEADER",
        "NAV",
        "SVG",
        "SCRIPT",
        "STYLE",
      ] as const;

      // Remove certain tags.
      if (
        TAGS_TO_REMOVE.includes(
          element.tagName as (typeof TAGS_TO_REMOVE)[number]
        )
      ) {
        return null;
      }

      const tagName = element.tagName;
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
        (node.tagName === "SPAN" || node.tagName === "A") &&
        node.children.every((child) => child.type === "TEXT")
      ) {
        return node.children.map(serialize).join(" ");
      }

      // If for some reason the node has no children, return an empty string.
      if (node.children.length === 0) {
        return "";
      }

      const children = node.children.map(serialize).join(" ").trim();
      return `<${node.tagName.toLowerCase()}>${children}</${node.tagName.toLowerCase()}>`;
    }

    if (node.type === "TEXT") {
      return node.text;
    }

    return "";
  }

  // Step 4: Get the title and prepend it.
  const str = (graph as GraphNodeOfType<"ELEMENT">).children
    .map(serialize)
    .join("\n");

  return `<title>${title}</title>\n${str}`;
}
