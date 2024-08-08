// lib/idl.ts
function idlHandler(key, handler) {
  chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
    if (request.key === key) {
      handler(request.message).then((response) => {
        sendResponse(response);
      }).catch((error) => {
        console.error("ERROR", error);
        sendResponse(undefined);
      });
      return true;
    }
  });
}

// lib/service_worker.ts
function getAbortController(storeKey) {
  const oldController = abortControllers.get(storeKey);
  oldController?.abort();
  const newController = new AbortController;
  abortControllers.set(storeKey, newController);
  return newController;
}
var abortControllers = new Map;
idlHandler("STORE", async ({ url, html }) => {
  html = html.replaceAll(new RegExp("<\\|.*\\|>", "g"), "");
  const controller = getAbortController(url);
  const response = await fetch(`http://localhost:11434/api/archive`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json"
    },
    body: JSON.stringify({ url, html }),
    signal: controller.signal
  });
  if (!response.ok) {
    throw new Error(`Failed to store ${url}: ${response.status} ${response.statusText}`);
  }
  await response.text();
  console.log(`Stored ${url}`);
});
