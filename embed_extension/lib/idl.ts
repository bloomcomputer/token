export interface IDLEntry {
  url: string;
  title: string;
  description: string | null;
  html: string;
}

export type IDL = {
  STORE: [IDLEntry, void];
};

export function idlSendMessage<K extends keyof IDL>(
  key: K,
  message: IDL[K][0]
): Promise<IDL[K][1]> {
  return new Promise((resolve) => {
    chrome.runtime.sendMessage({ key, message }, {}, (response) => {
      resolve(response);
    });
  });
}

export function idlHandler<K extends keyof IDL>(
  key: K,
  handler: (message: IDL[K][0]) => Promise<IDL[K][1]>
): void {
  chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
    if (request.key === key) {
      handler(request.message)
        .then((response) => {
          sendResponse(response);
        })
        .catch((error) => {
          console.error("ERROR", error);
          sendResponse(undefined);
        });
      return true;
    }
  });
}
