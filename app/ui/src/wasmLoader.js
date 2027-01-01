/**
 * Gemeinsamer WebAssembly-Loader für die sprachagnostische WASM-Plugin-Schiene
 * (Spec 028–033).
 *
 * Erwartete lineare Speicher-ABI:
 *   - memory: WebAssembly.Memory
 *   - alloc(len: u32) -> u32
 *   - dealloc(ptr: u32, len: u32)
 *   - <fn>(req_ptr: u32, req_len: u32) -> u64  // (res_ptr << 32) | res_len
 */

const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder("utf-8");
const moduleCache = new Map();

function isWindowsPlatform() {
  if (typeof navigator === "undefined") return false;
  const info = `${navigator.platform || ""} ${navigator.userAgent || ""}`;
  return /win/i.test(info);
}

/**
 * Erzeugt die plattformkonforme `sm-plugin`-URL (analog zu `paths.rs::plugin_entry_url`).
 */
export function pluginAssetUrl(pluginId, relPath) {
  const cleanId = String(pluginId || "").trim().replace(/^\/+|\/+$/g, "");
  const cleanRel = String(relPath || "").trim().replace(/\\/g, "/").replace(/^\/+/, "");
  if (!cleanId || !cleanRel) {
    throw new Error("pluginAssetUrl benötigt pluginId und relPath.");
  }
  const base = isWindowsPlatform()
    ? "http://sm-plugin.localhost"
    : "sm-plugin://localhost";
  return `${base}/${cleanId}/${cleanRel}`;
}

function resolveTargetUrl(urlOrSpec) {
  if (typeof urlOrSpec === "string") {
    const trimmed = urlOrSpec.trim();
    if (!trimmed) throw new Error("WASM-URL darf nicht leer sein.");
    return trimmed;
  }
  if (urlOrSpec && typeof urlOrSpec === "object") {
    return pluginAssetUrl(urlOrSpec.pluginId, urlOrSpec.file);
  }
  throw new Error("loadWasmModule erwartet eine URL oder { pluginId, file }.");
}

/**
 * Kapselt eine bereits instanziierte WebAssembly-Instanz mit der gemeinsamen JSON-ABI.
 */
export function createWasmAbiHandle(instance, url = "") {
  const exports = instance?.exports;
  const label = url ? ` (${url})` : "";
  if (!exports || typeof exports !== "object") {
    throw new Error(`WASM-Instanz enthält keine Exports${label}.`);
  }
  const memory = exports.memory;
  if (!(memory instanceof WebAssembly.Memory)) {
    throw new Error(`WASM-Modul exportiert kein gültiges 'memory'${label}.`);
  }
  if (typeof exports.alloc !== "function") {
    throw new Error(`WASM-Modul exportiert keine 'alloc'-Funktion${label}.`);
  }
  if (typeof exports.dealloc !== "function") {
    throw new Error(`WASM-Modul exportiert keine 'dealloc'-Funktion${label}.`);
  }
  if (typeof exports.__wasm_call_ctors === "function") {
    exports.__wasm_call_ctors();
  }

  function callJson(fnName, payload) {
    const fn = exports[fnName];
    if (typeof fn !== "function") {
      throw new Error(`WASM-Funktion '${fnName}' fehlt${label}.`);
    }

    const reqBytes = textEncoder.encode(JSON.stringify(payload));
    const reqLen = reqBytes.length;
    let reqPtr = 0;
    if (reqLen > 0) {
      reqPtr = exports.alloc(reqLen) >>> 0;
      if (reqPtr === 0) {
        throw new Error(`WASM alloc(${reqLen}) lieferte 0${label}.`);
      }
      new Uint8Array(memory.buffer, reqPtr, reqLen).set(reqBytes);
    }

    let packed;
    try {
      packed = fn(reqPtr, reqLen);
    } finally {
      if (reqPtr !== 0 && reqLen > 0) {
        exports.dealloc(reqPtr, reqLen);
      }
    }

    if (packed === undefined || packed === null) {
      throw new Error(`WASM-Funktion '${fnName}' lieferte keinen Rückgabewert${label}.`);
    }

    const big = BigInt.asUintN(64, BigInt(packed));
    const resPtr = Number((big >> 32n) & 0xffffffffn);
    const resLen = Number(big & 0xffffffffn);

    if (resPtr === 0 && resLen === 0) {
      throw new Error(`WASM-Funktion '${fnName}' lieferte eine leere Antwort${label}.`);
    }

    let text;
    try {
      // Frische View nach dem WASM-Aufruf (sicher nach memory.grow).
      const view = new Uint8Array(memory.buffer, resPtr, resLen);
      text = textDecoder.decode(view);
    } finally {
      if (resPtr !== 0 && resLen > 0) {
        exports.dealloc(resPtr, resLen);
      }
    }

    try {
      return JSON.parse(text);
    } catch (err) {
      throw new Error(
        `Ungültige JSON-Antwort aus '${fnName}'${label}: ${err?.message || err}`,
      );
    }
  }

  return {
    url,
    instance,
    exports,
    callJson,
  };
}

/**
 * Lädt und instanziiert ein WASM-Modul per URL oder `{ pluginId, file }`.
 * Laufende/fertige Promises werden gecacht; bei Fehlern wird der Cache-Eintrag entfernt.
 */
export async function loadWasmModule(urlOrSpec, options = {}) {
  const url = resolveTargetUrl(urlOrSpec);
  const { reload = false, imports = {}, fetchImpl = globalThis.fetch } = options;

  if (!reload && moduleCache.has(url)) {
    return moduleCache.get(url);
  }

  const loadPromise = (async () => {
    if (typeof fetchImpl !== "function") {
      throw new Error("fetch ist in dieser Umgebung nicht verfügbar.");
    }
    const res = await fetchImpl(url, { cache: "no-store" });
    if (!res.ok) {
      throw new Error(`WASM konnte nicht geladen werden (${res.status} ${res.statusText}): ${url}`);
    }

    let result;
    if (typeof WebAssembly.instantiateStreaming === "function") {
      try {
        result = await WebAssembly.instantiateStreaming(res.clone(), imports);
      } catch {
        const bytes = await res.arrayBuffer();
        result = await WebAssembly.instantiate(bytes, imports);
      }
    } else {
      const bytes = await res.arrayBuffer();
      result = await WebAssembly.instantiate(bytes, imports);
    }

    return createWasmAbiHandle(result.instance, url);
  })().catch((err) => {
    moduleCache.delete(url);
    throw err;
  });

  moduleCache.set(url, loadPromise);
  return loadPromise;
}

/**
 * Entfernt einen einzelnen oder alle Einträge aus dem WASM-Modul-Cache.
 */
export function clearWasmCache(urlOrSpec = null) {
  if (urlOrSpec === null || urlOrSpec === undefined) {
    moduleCache.clear();
    return;
  }
  moduleCache.delete(resolveTargetUrl(urlOrSpec));
}
