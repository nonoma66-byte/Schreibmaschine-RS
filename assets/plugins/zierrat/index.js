const PROCEDURAL_STYLES = new Set([
  "rahmen",
  "kupferstich",
  "negativ",
  "maeander",
  "guilloche",
  "schwellzug",
  "handdruck",
  "flechtband",
]);

function simpleHash(str) {
  let h = 2166136261;
  for (let i = 0; i < str.length; i += 1) {
    h ^= str.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return (h >>> 0).toString(16).padStart(8, "0");
}

function parseMacroAttrs(attrStr) {
  const get = (re) => {
    const m = attrStr.match(re);
    return m ? m[1] : null;
  };
  const stilRaw = get(/\bstil\s*:\s*"([^"]+)"/i) || get(/\bstil\s*:\s*([a-zA-Z0-9_-]+)/i);
  const zeilenRaw = get(/\bzeilen\s*:\s*(\d+)/i);
  const seedRaw = get(/\bseed\s*:\s*(\d+)/i);
  const farbeRaw = get(/\bfarbe\s*:\s*"([^"]+)"/i);
  const hoeheRaw = get(/\bhoehe\s*:\s*([0-9.]+)\s*(cm|mm|pt)/i);
  const hasPlate = /\bplate\s*:/i.test(attrStr);
  const hasFrame = /\bframe\s*:/i.test(attrStr);
  const hasCorner = /\bcorner\s*:/i.test(attrStr);

  let height_mm = null;
  if (hoeheRaw) {
    const hm = attrStr.match(/\bhoehe\s*:\s*([0-9.]+)\s*(cm|mm|pt)/i);
    if (hm) {
      const n = parseFloat(hm[1]);
      if (Number.isFinite(n)) {
        if (hm[2].toLowerCase() === "cm") height_mm = n * 10;
        else if (hm[2].toLowerCase() === "pt") height_mm = n * 0.352778;
        else height_mm = n;
      }
    }
  }

  return {
    stil: stilRaw ? stilRaw.toLowerCase() : null,
    zeilen: zeilenRaw ? Math.max(2, Math.min(4, parseInt(zeilenRaw, 10) || 3)) : 3,
    seed: seedRaw ? parseInt(seedRaw, 10) || 42 : 42,
    farbe: farbeRaw || null,
    height_mm,
    hasPlate,
    hasFrame,
    hasCorner,
  };
}

function rewriteSegment(segment, renderOrnament, assets, defaults) {
  let out = segment;

  // 1. #initiale(...)[...] -> 2-Schichten-Platte in _sm_gen/zierrat_<hash>.svg
  out = out.replace(/#initiale\(([^)]*)\)(?=\[)/g, (full, attrStr) => {
    const a = parseMacroAttrs(attrStr);
    if (a.hasPlate) return full;
    const stil = a.stil || defaults.initialStyle || "";
    if (!PROCEDURAL_STYLES.has(stil)) return full;

    const sizeMm = a.zeilen === 2 ? 12.0 : a.zeilen === 4 ? 22.0 : 17.0;
    const req = {
      kind: "initial_plate",
      style: stil,
      width_mm: sizeMm,
      height_mm: sizeMm,
      seed: a.seed,
      color_mode: defaults.colorMode || "buchdruck-sw",
      primary: defaults.primary || "currentColor",
      accent: a.farbe && a.farbe !== "auto" && a.farbe !== "akzent" ? a.farbe : defaults.accent || "#9e1b1b",
    };
    const key = simpleHash(JSON.stringify(req));
    const rel = `_sm_gen/zierrat_init_${key}.svg`;
    if (!assets[rel]) {
      const resp = renderOrnament(req);
      if (!resp?.ok || !resp.svg) return full;
      assets[rel] = resp.svg;
    }
    const cleanAttrs = attrStr.trim();
    return cleanAttrs
      ? `#initiale(${cleanAttrs}, plate: "/${rel}")`
      : `#initiale(plate: "/${rel}")`;
  });

  // 2. #zierkasten(...)[...] / #zierrahmen(...)[...] -> Vollrahmen (feste hoehe:) oder 9-Slice-Eckstück
  out = out.replace(/#(zierkasten|zierrahmen)\(([^)]*)\)(?=\[)/g, (full, macro, attrStr) => {
    const a = parseMacroAttrs(attrStr);
    if (a.hasFrame || a.hasCorner) return full;
    const stil = a.stil || "";
    if (!PROCEDURAL_STYLES.has(stil)) return full;

    const isFixed = a.height_mm !== null && a.height_mm > 0;
    const req = {
      kind: isFixed ? "frame" : "corner",
      style: stil,
      width_mm: isFixed ? 120.0 : 10.0,
      height_mm: isFixed ? a.height_mm : 10.0,
      seed: a.seed,
      color_mode: defaults.colorMode || "buchdruck-sw",
      primary: defaults.primary || "currentColor",
      accent: a.farbe && a.farbe !== "auto" && a.farbe !== "akzent" ? a.farbe : defaults.accent || "#9e1b1b",
    };
    const key = simpleHash(JSON.stringify(req));
    const rel = `_sm_gen/zierrat_${req.kind}_${key}.svg`;
    if (!assets[rel]) {
      const resp = renderOrnament(req);
      if (!resp?.ok || !resp.svg) return full;
      assets[rel] = resp.svg;
    }
    const paramName = isFixed ? "frame" : "corner";
    const cleanAttrs = attrStr.trim();
    return cleanAttrs
      ? `#${macro}(${cleanAttrs}, ${paramName}: "/${rel}")`
      : `#${macro}(${paramName}: "/${rel}")`;
  });

  return out;
}

/**
 * Übersetzt prozedurale `#initiale` / `#zierkasten` / `#zierrahmen`-Aufrufe ins Staging,
 * ohne Codeblöcke (```...```) oder Inline-Code (`...`) anzutasten.
 */
export function applyZierratStaging(input, renderOrnament, assets = {}, defaults = {}) {
  if (!input || typeof renderOrnament !== "function") return input;
  const tokenRegex = /(```[\s\S]*?```|`[^`\n]*`)/g;
  let out = "";
  let lastIndex = 0;
  let match;
  while ((match = tokenRegex.exec(input)) !== null) {
    if (match.index > lastIndex) {
      out += rewriteSegment(input.slice(lastIndex, match.index), renderOrnament, assets, defaults);
    }
    out += match[0];
    lastIndex = match.index + match[0].length;
  }
  if (lastIndex < input.length) {
    out += rewriteSegment(input.slice(lastIndex), renderOrnament, assets, defaults);
  }
  return out;
}

export async function register(ctx) {
  let wasmPromise = null;

  async function getWasm() {
    if (!wasmPromise) {
      wasmPromise = ctx.wasm.load("zierrat.wasm").catch((err) => {
        wasmPromise = null;
        throw err;
      });
    }
    return wasmPromise;
  }

  async function renderOrnamentAsync(req) {
    const handle = await getWasm();
    return handle.callJson("render_ornament", req);
  }

  window.__smZierratEngine = {
    renderOrnament: renderOrnamentAsync,
  };

  const disposeExport = ctx.export.beforeCompile(async (job) => {
    let handle = null;
    try {
      handle = await getWasm();
    } catch {
      // Fallback: ohne zierrat.wasm laufen native Typst-/Spec-023-Makros weiter.
      return job;
    }

    const renderSync = (req) => handle.callJson("render_ornament", req);
    const defaults = {
      colorMode: job?.overrides?.setzkasten_color_mode || "buchdruck-sw",
      initialStyle: job?.overrides?.setzkasten_initial_style || "",
      primary: job?.overrides?.setzkasten_primary || "currentColor",
      accent: job?.overrides?.setzkasten_accent || "#9e1b1b",
    };

    const chapters = (job?.chapters || []).map((ch) => {
      const next = applyZierratStaging(ch.content || "", renderSync, job.assets, defaults);
      return next === ch.content ? ch : { ...ch, content: next };
    });
    return { ...job, chapters };
  });

  return () => {
    if (typeof disposeExport === "function") disposeExport();
    if (window.__smZierratEngine) delete window.__smZierratEngine;
  };
}
