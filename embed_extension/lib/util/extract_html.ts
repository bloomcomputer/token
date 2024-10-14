const DISCARD_TAGS = [
  "HEADER",
  "FOOTER",
  "DIALOG",
  "NAV",
  "SVG",
  "SCRIPT",
  "STYLE",
  "CODE",
];

const SUBSTITUTE_TAGS: Record<string, string | undefined> = {
  STRONG: "B",
  EM: "I",
  SPAN: "P",
};

// Loosely adapted from Trafilatura.
// https://github.com/adbar/trafilatura/blob/master/trafilatura/xpaths.py
const DISCARD_CLASSES = [
  "article-infos",
  "attachment",
  "banner",
  "blurred",
  "bmdh",
  "btn",
  "BtnGroup",
  "bread-crumb",
  "breadcrumb",
  "byline",
  "consent",
  "cookie",
  "criteo",
  "data-lp-replacement-content",
  "dpsp-content",
  "dropdown",
  "embed",
  "embedded",
  "expand",
  "error",
  "footer",
  "menu",
  "message-container",
  "meta",
  "modal-content",
  "mol-factbox",
  "most-popular",
  "MostPopularStories",
  "nav",
  "navbar",
  "navbox",
  "navigation",
  "newsletter",
  "nfoline",
  "obfuscated",
  "options",
  "outbrain",
  "overlay",
  "paid-content",
  "paidcontent",
  "permission",
  "post-nav",
  "premium",
  "rating",
  "related",
  "share",
  "sidebar",
  "slide",
  "social",
  "subnav",
  "syndication",
  "taboola",
  "tags",
  "timestamp",
  "user-info",
  "user-profile",
  "viewport",
  "viral",
  "widget",
  "xg1",
  "yin",
  "ZendeskForm",
  "zlylin",
  "code",
];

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

function shouldDiscardClasses(element: HTMLElement) {
  if (DISCARD_CLASSES.some((cls) => element.classList?.contains(cls))) {
    return true;
  }

  function discardClassOrId(cls: string) {
    return (
      cls.startsWith("ad") ||
      cls.endsWith("ad") ||
      cls.startsWith("social") ||
      cls.endsWith("social") ||
      cls.startsWith("socials") ||
      cls.endsWith("socials") ||
      cls.startsWith("dropdown") ||
      cls.endsWith("dropdown") ||
      cls.startsWith("error") ||
      cls.endsWith("error") ||
      cls.startsWith("code") ||
      cls.endsWith("code") ||
      cls.includes("code-")
    );
  }

  if (
    Array.from(String(element.className ?? "").split(" ")).some(
      discardClassOrId
    )
  ) {
    return true;
  }

  const id = element.id || "";
  if (discardClassOrId(id)) {
    return true;
  }

  return false;
}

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
    if (shouldDiscardClasses(node as HTMLElement)) {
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
      if (element.textContent?.trim() === "") {
        return null;
      }
      if (element.ariaHidden) {
        return null;
      }
      if ((element as HTMLElement).hidden) {
        return null;
      }
      if ((element as HTMLElement).style?.display === "none") {
        return null;
      }
      if ((element as HTMLElement).style?.visibility === "none") {
        return null;
      }
      if (parseFloat((element as HTMLElement).style?.opacity ?? "1.0") < 0.1) {
        return null;
      }

      if (
        DISCARD_TAGS.includes(element.tagName as (typeof DISCARD_TAGS)[number])
      ) {
        // Remove certain tags.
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
      const tagName = (
        SUBSTITUTE_TAGS[node.tagName] ?? node.tagName
      ).toLowerCase();

      // Make representation smaller for any nodes of a small text size.
      // Or tables. Tables stink.
      if (children.length < 600 || tagName === "table") {
        let newChildren = children;
        // Replace all HTML closing tags with a semicolon.
        newChildren = newChildren.replace(/<\/[^<]*>/g, "\n");
        // Replace all HTML opening tags with nothing.
        newChildren = newChildren.replace(/<[^<]*>/g, "");

        return `<${tagName}>${newChildren}</${tagName}>`;
      }

      return `<${tagName}>${children}</${tagName}>`;
    }

    if (node.type === "TEXT") {
      return node.text.replaceAll("<", "&lt;").replaceAll(">", "&gt;");
    }

    return "";
  }

  // Step 4: Get the title and prepend it.
  const str = (graph as GraphNodeOfType<"ELEMENT">).children
    .map(serialize)
    .join("\n");

  return str;
}
