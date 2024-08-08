import { debounce } from "lodash";

import { removeUnneededHTML } from "./content_script/unneeded_html";
import { idlSendMessage } from "./idl";

// ##############################
// HELPERS
// ##############################

const sendHTMLToServiceWorker = debounce(() => {
  const url = window.location.toString();
  if (!url.startsWith("http")) {
    return;
  }

  const html = document.documentElement?.innerHTML;

  idlSendMessage("STORE", {
    url,
    html: removeUnneededHTML(html),
  });
}, 100);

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
