var __create = Object.create;
var __getProtoOf = Object.getPrototypeOf;
var __defProp = Object.defineProperty;
var __getOwnPropNames = Object.getOwnPropertyNames;
var __hasOwnProp = Object.prototype.hasOwnProperty;
var __toESM = (mod, isNodeMode, target) => {
  target = mod != null ? __create(__getProtoOf(mod)) : {};
  const to = isNodeMode || !mod || !mod.__esModule ? __defProp(target, "default", { value: mod, enumerable: true }) : target;
  for (let key of __getOwnPropNames(mod))
    if (!__hasOwnProp.call(to, key))
      __defProp(to, key, {
        get: () => mod[key],
        enumerable: true
      });
  return to;
};
var __commonJS = (cb, mod) => () => (mod || cb((mod = { exports: {} }).exports, mod), mod.exports);

// node_modules/lru_map/dist/lru.js
var require_lru = __commonJS((exports, module) => {
  (function(g, c) {
    typeof exports == "object" && typeof module != "undefined" ? c(exports) : typeof define == "function" && define.amd ? define(["exports"], c) : c((g = g || self).lru_map = g.lru_map || {});
  })(exports, function(g) {
    const c = Symbol("newer"), e = Symbol("older");

    class n {
      constructor(a, b) {
        typeof a !== "number" && (b = a, a = 0), this.size = 0, this.limit = a, this.oldest = this.newest = undefined, this._keymap = new Map, b && (this.assign(b), a < 1 && (this.limit = this.size));
      }
      _markEntryAsUsed(a) {
        if (a === this.newest)
          return;
        a[c] && (a === this.oldest && (this.oldest = a[c]), a[c][e] = a[e]), a[e] && (a[e][c] = a[c]), a[c] = undefined, a[e] = this.newest, this.newest && (this.newest[c] = a), this.newest = a;
      }
      assign(a) {
        let b, d = this.limit || Number.MAX_VALUE;
        this._keymap.clear();
        let m = a[Symbol.iterator]();
        for (let h = m.next();!h.done; h = m.next()) {
          let f = new l(h.value[0], h.value[1]);
          this._keymap.set(f.key, f), b ? (b[c] = f, f[e] = b) : this.oldest = f, b = f;
          if (d-- == 0)
            throw new Error("overflow");
        }
        this.newest = b, this.size = this._keymap.size;
      }
      get(a) {
        var b = this._keymap.get(a);
        return b ? (this._markEntryAsUsed(b), b.value) : undefined;
      }
      set(a, b) {
        var d = this._keymap.get(a);
        return d ? (d.value = b, this._markEntryAsUsed(d), this) : (this._keymap.set(a, d = new l(a, b)), this.newest ? (this.newest[c] = d, d[e] = this.newest) : this.oldest = d, this.newest = d, ++this.size, this.size > this.limit && this.shift(), this);
      }
      shift() {
        var a = this.oldest;
        if (a)
          return this.oldest[c] ? (this.oldest = this.oldest[c], this.oldest[e] = undefined) : (this.oldest = undefined, this.newest = undefined), a[c] = a[e] = undefined, this._keymap.delete(a.key), --this.size, [a.key, a.value];
      }
      find(a) {
        let b = this._keymap.get(a);
        return b ? b.value : undefined;
      }
      has(a) {
        return this._keymap.has(a);
      }
      delete(a) {
        var b = this._keymap.get(a);
        return b ? (this._keymap.delete(b.key), b[c] && b[e] ? (b[e][c] = b[c], b[c][e] = b[e]) : b[c] ? (b[c][e] = undefined, this.oldest = b[c]) : b[e] ? (b[e][c] = undefined, this.newest = b[e]) : this.oldest = this.newest = undefined, this.size--, b.value) : undefined;
      }
      clear() {
        this.oldest = this.newest = undefined, this.size = 0, this._keymap.clear();
      }
      keys() {
        return new j(this.oldest);
      }
      values() {
        return new k(this.oldest);
      }
      entries() {
        return this;
      }
      [Symbol.iterator]() {
        return new i(this.oldest);
      }
      forEach(a, b) {
        typeof b !== "object" && (b = this);
        let d = this.oldest;
        for (;d; )
          a.call(b, d.value, d.key, this), d = d[c];
      }
      toJSON() {
        for (var a = new Array(this.size), b = 0, d = this.oldest;d; )
          a[b++] = { key: d.key, value: d.value }, d = d[c];
        return a;
      }
      toString() {
        for (var a = "", b = this.oldest;b; )
          a += String(b.key) + ":" + b.value, b = b[c], b && (a += " < ");
        return a;
      }
    }
    g.LRUMap = n;
    function l(a, b) {
      this.key = a, this.value = b, this[c] = undefined, this[e] = undefined;
    }
    function i(a) {
      this.entry = a;
    }
    i.prototype[Symbol.iterator] = function() {
      return this;
    }, i.prototype.next = function() {
      let a = this.entry;
      return a ? (this.entry = a[c], { done: false, value: [a.key, a.value] }) : { done: true, value: undefined };
    };
    function j(a) {
      this.entry = a;
    }
    j.prototype[Symbol.iterator] = function() {
      return this;
    }, j.prototype.next = function() {
      let a = this.entry;
      return a ? (this.entry = a[c], { done: false, value: a.key }) : { done: true, value: undefined };
    };
    function k(a) {
      this.entry = a;
    }
    k.prototype[Symbol.iterator] = function() {
      return this;
    }, k.prototype.next = function() {
      let a = this.entry;
      return a ? (this.entry = a[c], { done: false, value: a.value }) : { done: true, value: undefined };
    };
  });
});

// lib/service_worker.ts
var import_lru_map = __toESM(require_lru(), 1);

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
var urlCache = new import_lru_map.LRUMap(100);
idlHandler("STORE", async ({ url, html }) => {
  if (urlCache.get(url) === html) {
    return;
  }
  urlCache.set(url, html);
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
});
