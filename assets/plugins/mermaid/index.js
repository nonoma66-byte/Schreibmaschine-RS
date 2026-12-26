const MERMAID_BLOCK_RE = /```mermaid[ \t]*\r?\n([\s\S]*?)\r?\n```/g;

const STYLES = [
  { id: "standard", label: "Standard", theme: "default" },
  { id: "neutral", label: "Neutral / Grau", theme: "neutral" },
  { id: "pastell", label: "Pastell", theme: "base", themeVariables: { primaryColor: "#e6eef8", primaryTextColor: "#1f2937", primaryBorderColor: "#94a3b8", lineColor: "#64748b", secondaryColor: "#fef3c7", tertiaryColor: "#dcfce7" } },
  { id: "kontrast", label: "Kontrast", theme: "base", themeVariables: { primaryColor: "#111827", primaryTextColor: "#ffffff", primaryBorderColor: "#000000", lineColor: "#111827", secondaryColor: "#374151", tertiaryColor: "#6b7280" } },
  { id: "schraffur-sw", label: "Schraffur S/W", theme: "neutral" },
];

const STYLE_MAP = new Map(STYLES.map((s) => [s.id, s]));

const HATCH_PATTERN_IDS = [
  "sm-hatch-diag-r",
  "sm-hatch-cross",
  "sm-hatch-dots",
  "sm-hatch-horiz",
  "sm-hatch-diag-l",
  "sm-hatch-vert",
];

const HATCH_DEFS = `<defs id="sm-hatch-defs">
  <pattern id="sm-hatch-diag-r" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
    <rect width="8" height="8" fill="#ffffff"/>
    <line x1="0" y1="0" x2="0" y2="8" stroke="#111111" stroke-width="1.6"/>
  </pattern>
  <pattern id="sm-hatch-cross" width="8" height="8" patternUnits="userSpaceOnUse">
    <rect width="8" height="8" fill="#ffffff"/>
    <path d="M0 0 L8 8 M8 0 L0 8" stroke="#111111" stroke-width="1.1"/>
  </pattern>
  <pattern id="sm-hatch-dots" width="7" height="7" patternUnits="userSpaceOnUse">
    <rect width="7" height="7" fill="#ffffff"/>
    <circle cx="3.5" cy="3.5" r="1.4" fill="#111111"/>
  </pattern>
  <pattern id="sm-hatch-horiz" width="8" height="6" patternUnits="userSpaceOnUse">
    <rect width="8" height="6" fill="#ffffff"/>
    <line x1="0" y1="3" x2="8" y2="3" stroke="#111111" stroke-width="1.3"/>
  </pattern>
  <pattern id="sm-hatch-diag-l" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(-45)">
    <rect width="8" height="8" fill="#ffffff"/>
    <line x1="0" y1="0" x2="0" y2="8" stroke="#111111" stroke-width="1.6"/>
  </pattern>
  <pattern id="sm-hatch-vert" width="6" height="8" patternUnits="userSpaceOnUse">
    <rect width="6" height="8" fill="#ffffff"/>
    <line x1="3" y1="0" x2="3" y2="8" stroke="#111111" stroke-width="1.3"/>
  </pattern>
</defs>`;

const EXAMPLE_DIAGRAM = `%% sm: style=neutral width=85%
flowchart LR
    A[Idee] --> B[Entwurf]
    B --> C[Lektorat]
    C --> D[Buch-PDF]`;

let mermaidLoadPromise = null;
let renderSeq = 0;

function loadMermaidRuntime() {
  if (typeof window === "undefined") {
    return Promise.reject(new Error("Mermaid benötigt eine Browser-/WebView-Umgebung."));
  }
  if (window.mermaid) {
    return Promise.resolve(window.mermaid);
  }
  if (mermaidLoadPromise) {
    return mermaidLoadPromise;
  }

  mermaidLoadPromise = new Promise((resolve, reject) => {
    const scriptUrl = new URL("./mermaid.min.js", import.meta.url).href;
    const script = document.createElement("script");
    script.src = scriptUrl;
    script.async = true;
    script.onload = () => {
      const m = window.mermaid;
      if (!m) {
        reject(new Error("mermaid.min.js wurde geladen, aber window.mermaid fehlt."));
        return;
      }
      // htmlLabels: false verhindert <foreignObject>, damit Typst echte SVG-<text>-Knoten rendert.
      m.initialize({
        startOnLoad: false,
        securityLevel: "loose",
        theme: "neutral",
        htmlLabels: false,
        flowchart: {
          htmlLabels: false,
        },
        sequence: {
          useMaxWidth: false,
        },
      });
      resolve(m);
    };
    script.onerror = () => {
      mermaidLoadPromise = null;
      reject(new Error(`Lokales Mermaid-Bundle konnte nicht geladen werden (${scriptUrl}).`));
    };
    document.head.appendChild(script);
  });

  return mermaidLoadPromise;
}

/**
 * Liest optionale `%% sm: style=... width=... caption="..."`-Kopfzeile aus Mermaid-Code.
 */
export function parseSmHeader(code) {
  const lines = String(code || "").split(/\r?\n/);
  const first = (lines[0] || "").trim();
  const meta = {
    style: "neutral",
    width: "92%",
    caption: "",
    body: String(code || ""),
  };

  const match = first.match(/^%%\s*sm\s*:\s*(.*)$/i);
  if (!match) return meta;

  const rest = match[1];
  const styleM = rest.match(/\bstyle=([A-Za-z0-9_-]+)/i);
  if (styleM && STYLE_MAP.has(styleM[1].toLowerCase())) {
    meta.style = styleM[1].toLowerCase();
  }
  const widthM = rest.match(/\bwidth=([0-9]+(?:\.[0-9]+)?%)/i);
  if (widthM) {
    meta.width = widthM[1];
  }
  const capM = rest.match(/\bcaption="((?:\\"|[^"])*)"/i);
  if (capM) {
    meta.caption = capM[1].replace(/\\"/g, '"');
  }
  meta.body = lines.slice(1).join("\n");
  return meta;
}

/**
 * Schreibt oder aktualisiert die `%% sm:`-Kopfzeile am Anfang des Mermaid-Codes.
 */
export function upsertSmHeader(code, patch = {}) {
  const current = parseSmHeader(code);
  const style = patch.style && STYLE_MAP.has(patch.style) ? patch.style : current.style;
  const width = patch.width || current.width || "92%";
  const caption = patch.caption !== undefined ? String(patch.caption || "") : current.caption;

  const parts = [`style=${style}`, `width=${width}`];
  if (caption.trim()) {
    parts.push(`caption="${caption.trim().replace(/"/g, '\\"')}"`);
  }
  const body = String(current.body || "").replace(/^\r?\n/, "");
  return `%% sm: ${parts.join(" ")}\n${body}`;
}

function escapeTypstBrackets(str) {
  return String(str || "").replace(/\]/g, "\\]");
}

/**
 * Normalisiert SVG-Maße und Namespace für den Typst-Vektorexport.
 */
export function normalizeSvgForTypst(svgText) {
  let svg = String(svgText || "").trim();
  if (!svg.startsWith("<svg")) return svg;

  if (!/xmlns=/.test(svg.slice(0, svg.indexOf(">") + 1))) {
    svg = svg.replace("<svg", '<svg xmlns="http://www.w3.org/2000/svg"');
  }

  const openTagEnd = svg.indexOf(">");
  let openTag = svg.slice(0, openTagEnd + 1);
  const rest = svg.slice(openTagEnd + 1);

  const vbMatch = openTag.match(/viewBox="([^"]+)"/i);
  if (vbMatch) {
    const nums = vbMatch[1].trim().split(/[\s,]+/).map(Number);
    if (nums.length === 4 && nums[2] > 0 && nums[3] > 0) {
      const w = Math.ceil(nums[2]);
      const h = Math.ceil(nums[3]);
      openTag = openTag
        .replace(/\swidth="[^"]*"/i, "")
        .replace(/\sheight="[^"]*"/i, "")
        .replace(/\sstyle="[^"]*"/i, "");
      openTag = openTag.replace(/>$/, ` width="${w}" height="${h}">`);
    }
  }

  return openTag + rest;
}

function isNeutralFill(fill) {
  const f = String(fill || "").trim().toLowerCase();
  if (!f || f === "none" || f === "transparent") return true;
  if (f.startsWith("url(")) return true;
  if (f === "#fff" || f === "#ffffff" || f === "white") return true;
  if (f === "#000" || f === "#000000" || f === "black") return true;
  if (f === "#f4f4f4" || f === "#f9f9f9" || f === "#fafafa") return true;
  return false;
}

/**
 * Injiziert drucktaugliche Schwarzweiß-Schraffuren (`<defs><pattern>`) in ein Mermaid-SVG.
 * Arbeitet identisch für Live-Vorschau im Editor und PDF-Export über Typst.
 */
export function applyHatchStyleToSvg(svgText) {
  const svg = String(svgText || "");
  if (typeof DOMParser === "undefined") {
    return svg.replace(/(<svg[^>]*>)/i, `$1${HATCH_DEFS}`);
  }

  try {
    const doc = new DOMParser().parseFromString(svg, "image/svg+xml");
    const root = doc.documentElement;
    if (!root || root.tagName.toLowerCase() !== "svg") return svg;

    // Vorhandenes <defs id="sm-hatch-defs"> vermeiden
    if (!root.querySelector("#sm-hatch-defs")) {
      const defsDoc = new DOMParser().parseFromString(
        `<svg xmlns="http://www.w3.org/2000/svg">${HATCH_DEFS}</svg>`,
        "image/svg+xml",
      );
      const defsNode = doc.importNode(defsDoc.documentElement.firstChild, true);
      root.insertBefore(defsNode, root.firstChild);
    }

    const colorToPattern = new Map();
    let patIdx = 0;

    const patternFor = (colorKey) => {
      const k = String(colorKey || "").trim().toLowerCase();
      if (!colorToPattern.has(k)) {
        colorToPattern.set(k, HATCH_PATTERN_IDS[patIdx % HATCH_PATTERN_IDS.length]);
        patIdx += 1;
      }
      return `url(#${colorToPattern.get(k)})`;
    };

    const shapes = root.querySelectorAll("rect, polygon, path, circle, ellipse");
    for (const el of shapes) {
      if (el.closest("defs")) continue;
      const cls = el.getAttribute("class") || "";
      if (cls.includes("background")) {
        el.setAttribute("fill", "#ffffff");
        continue;
      }

      const styleAttr = el.getAttribute("style") || "";
      const styleFillM = styleAttr.match(/fill\s*:\s*([^;]+)/i);
      const attrFill = el.getAttribute("fill") || "";
      const effectiveFill = styleFillM ? styleFillM[1].trim() : attrFill;

      if (!isNeutralFill(effectiveFill)) {
        const pat = patternFor(effectiveFill);
        el.setAttribute("fill", pat);
        el.setAttribute("stroke", "#111111");
        if (!el.getAttribute("stroke-width")) {
          el.setAttribute("stroke-width", "1.2");
        }
        if (styleFillM) {
          const cleaned = styleAttr
            .replace(/fill\s*:\s*[^;]+;?/gi, `fill: ${pat};`)
            .replace(/stroke\s*:\s*[^;]+;?/gi, "stroke: #111111;");
          el.setAttribute("style", cleaned);
        }
      }
    }

    // Texte für den Buchdruck scharf schwarz halten
    for (const t of root.querySelectorAll("text, tspan")) {
      t.setAttribute("fill", "#111111");
    }

    return new XMLSerializer().serializeToString(root);
  } catch {
    return svg.replace(/(<svg[^>]*>)/i, `$1${HATCH_DEFS}`);
  }
}

function buildInitDirective(styleId) {
  const cfg = STYLE_MAP.get(styleId) || STYLE_MAP.get("neutral");
  const initObj = {
    theme: cfg.theme || "neutral",
    htmlLabels: false,
    flowchart: { htmlLabels: false },
  };
  if (cfg.themeVariables) {
    initObj.themeVariables = cfg.themeVariables;
  }
  return `%%{init: ${JSON.stringify(initObj)}}%%\n`;
}

async function renderSvg(rawCode) {
  const mermaid = await loadMermaidRuntime();
  const meta = parseSmHeader(rawCode);
  const body = meta.body.trim();
  const hasInit = /^%%\{init:/i.test(body);
  const themedSource = hasInit ? body : `${buildInitDirective(meta.style)}${body}`;

  renderSeq += 1;
  const id = `sm-mermaid-${renderSeq}`;
  const result = await mermaid.render(id, themedSource);
  let svg = typeof result === "string" ? result : result.svg;
  svg = normalizeSvgForTypst(svg);
  if (meta.style === "schraffur-sw") {
    svg = applyHatchStyleToSvg(svg);
  }
  return { svg, meta };
}

function buildCardHeader(headerEl, code, widgetCtx) {
  if (!headerEl || !widgetCtx) return;
  const meta = parseSmHeader(code);
  headerEl.innerHTML = "";

  const left = document.createElement("span");
  left.className = "cm-block-widget-lang";
  left.textContent = meta.caption ? `mermaid · ${meta.caption}` : "mermaid";

  const right = document.createElement("div");
  right.className = "cm-mermaid-head-actions";

  const editBtn = document.createElement("button");
  editBtn.type = "button";
  editBtn.className = "cm-block-widget-edit";
  editBtn.textContent = "Bearbeiten";
  editBtn.title = "In der Diagramm-Werkstatt bearbeiten";
  editBtn.addEventListener("mousedown", (e) => {
    e.preventDefault();
    e.stopPropagation();
  });
  editBtn.addEventListener("click", (e) => {
    e.preventDefault();
    e.stopPropagation();
    window.dispatchEvent(
      new CustomEvent("sm:open-diagram-workshop", {
        detail: {
          code,
          onApply: widgetCtx.replaceCode,
        },
      }),
    );
  });

  const styleSelect = document.createElement("select");
  styleSelect.className = "cm-mermaid-style-select";
  styleSelect.title = "Diagramm-Stil wechseln";
  for (const s of STYLES) {
    const opt = document.createElement("option");
    opt.value = s.id;
    opt.textContent = s.label;
    if (s.id === meta.style) opt.selected = true;
    styleSelect.append(opt);
  }
  styleSelect.addEventListener("mousedown", (e) => e.stopPropagation());
  styleSelect.addEventListener("change", (e) => {
    e.stopPropagation();
    const nextCode = upsertSmHeader(code, { style: styleSelect.value });
    widgetCtx.replaceCode(nextCode);
  });

  const codeBtn = document.createElement("button");
  codeBtn.type = "button";
  codeBtn.className = "cm-block-widget-edit";
  codeBtn.textContent = "</> Code";
  codeBtn.title = "Mermaid-Quelltext anzeigen";
  codeBtn.addEventListener("mousedown", (e) => {
    e.preventDefault();
    e.stopPropagation();
  });
  codeBtn.addEventListener("click", (e) => {
    e.preventDefault();
    e.stopPropagation();
    widgetCtx.focusCode();
  });

  right.append(editBtn, styleSelect, codeBtn);
  headerEl.append(left, right);
}

export async function register(ctx) {
  // Gemeinsame API für die Diagramm-Werkstatt (identische Render- & Schraffur-Pipeline)
  window.__smMermaidWorkshop = {
    styles: STYLES,
    parseSmHeader,
    upsertSmHeader,
    applyHatchStyleToSvg,
    async renderPreviewSvg(code) {
      const { svg } = await renderSvg(code);
      return svg;
    },
  };

  const disposeWidget = ctx.editor.registerBlockWidget({
    language: "mermaid",
    render(code, container, widgetCtx) {
      buildCardHeader(widgetCtx?.headerEl, code, widgetCtx);
      container.innerHTML = "";
      const placeholder = document.createElement("div");
      placeholder.className = "cm-block-widget-status";
      placeholder.textContent = "Diagramm wird gerendert…";
      container.appendChild(placeholder);

      return renderSvg(code)
        .then(({ svg }) => {
          container.innerHTML = svg;
        })
        .catch((err) => {
          container.innerHTML = "";
          const errBox = document.createElement("div");
          errBox.className = "cm-block-widget-error";
          errBox.textContent = `Mermaid-Fehler: ${err.message || err}`;
          container.appendChild(errBox);
        })
        .finally(() => {
          widgetCtx?.requestMeasure?.();
        });
    },
  });

  ctx.commands.register({
    id: "mermaid.insertExample",
    title: "Mermaid-Diagramm einfügen",
    run() {
      ctx.editor.insert(`\n\`\`\`mermaid\n${EXAMPLE_DIAGRAM}\n\`\`\`\n`);
    },
  });

  const disposeExport = ctx.export.beforeCompile(async (job) => {
    let idx = 0;
    for (const chapter of job.chapters) {
      MERMAID_BLOCK_RE.lastIndex = 0;
      const matches = [...chapter.content.matchAll(MERMAID_BLOCK_RE)];
      if (matches.length === 0) continue;

      let updated = "";
      let cursor = 0;
      for (const m of matches) {
        updated += chapter.content.slice(cursor, m.index);
        idx += 1;
        const assetRel = `_sm_gen/mermaid_${idx}.svg`;
        try {
          const { svg, meta } = await renderSvg(m[1]);
          job.assets[assetRel] = svg;
          const width = meta.width || "92%";
          if (meta.caption && meta.caption.trim()) {
            updated += `#figure(image("/${assetRel}", width: ${width}), caption: [${escapeTypstBrackets(meta.caption.trim())}])`;
          } else {
            updated += `#figure(image("/${assetRel}", width: ${width}))`;
          }
        } catch (err) {
          ctx.notify(`Mermaid-Export-Hinweis (${chapter.file}): ${err.message || err}`, true);
          updated += m[0];
        }
        cursor = m.index + m[0].length;
      }
      updated += chapter.content.slice(cursor);
      chapter.content = updated;
    }
    return job;
  });

  return () => {
    disposeWidget();
    disposeExport();
    if (window.__smMermaidWorkshop) {
      delete window.__smMermaidWorkshop;
    }
  };
}
