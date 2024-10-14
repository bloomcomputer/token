import { debounce } from "lodash";

import { extractHTML } from "./util/extract_html";
import { idlSendMessage } from "./idl";

// ##############################
// HELPERS
// ##############################

function getMetaDescription() {
  const metaDescription = document.querySelector('meta[name="description"]');
  return metaDescription ? metaDescription.getAttribute("content") : null;
}

const sendHTMLToServiceWorker = debounce(() => {
  const url = window.location.toString();
  if (!url.startsWith("http")) {
    return;
  }

  idlSendMessage("STORE", {
    url,
    title: document.title,
    description: getMetaDescription(),
    html: extractHTML(document.body as HTMLBodyElement),
  });
}, 2000);

// ##############################
// MAIN
// ##############################

// Send HTML to service worker immediately.
sendHTMLToServiceWorker();

// When the window location changes, send the HTML to the server again.
{
  window.addEventListener("popstate", sendHTMLToServiceWorker);

  // Override pushState and replaceState using JavaScript interop
  const originalPushState = history.pushState;
  history.pushState = function (...args) {
    originalPushState.apply(this, args);
    sendHTMLToServiceWorker();
  };

  const originalReplaceState = history.replaceState;
  history.replaceState = function (...args) {
    originalReplaceState.apply(this, args);
    sendHTMLToServiceWorker();
  };
}

// When observer detects a change, send the HTML to the server again.
{
  const observer = new MutationObserver(sendHTMLToServiceWorker);
  observer.observe(document.documentElement, {
    childList: true,
    subtree: true,
  });
}
