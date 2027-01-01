const MERMAID_BLOCK_RE = /```mermaid[ \t]*\r?\n([\s\S]*?)\r?\n```/g;
const CHART_BLOCK_RE = /```chart[ \t]*\r?\n([\s\S]*?)\r?\n```/g;

const STYLES = [
  { id: "standard", label: "Standard", theme: "default" },
  { id: "neutral", label: "Neutral / Grau", theme: "neutral" },
  { id: "pastell", label: "Pastell", theme: "base", themeVariables: { primaryColor: "#e6eef8", primaryTextColor: "#1f2937", primaryBorderColor: "#94a3b8", lineColor: "#64748b", secondaryColor: "#fef3c7", tertiaryColor: "#dcfce7" } },
  { id: "kontrast", label: "Kontrast", theme: "base", themeVariables: { primaryColor: "#111827", primaryTextColor: "#ffffff", primaryBorderColor: "#000000", lineColor: "#111827", secondaryColor: "#374151", tertiaryColor: "#6b7280" } },
  { id: "schraffur-sw", label: "Schraffur S/W", theme: "neutral" },
];

const CHART_PATTERNS = [
  { id: "vollton", label: "1. Vollton Schwarz" },
  { id: "weiss", label: "2. Reines Weiß" },
  { id: "diag-rechts", label: "3. Diagonal rechts" },
  { id: "diag-links", label: "4. Diagonal links" },
  { id: "wellen", label: "5. Wellen (waag.)" },
  { id: "waagerecht", label: "6. Waagerecht" },
  { id: "senkrecht", label: "7. Senkrecht" },
  { id: "kreuz", label: "8. Kreuzschraffur" },
  { id: "punkte", label: "9. Punkt-Raster" },
  { id: "wellen-diag", label: "10. Wellen (diag.)" },
];

const CHART_TYPES = [
  { id: "bar", label: "Balken (vertikal)" },
  { id: "bar-h", label: "Balken (horizontal)" },
  { id: "bar-stacked", label: "Balken (gestapelt)" },
  { id: "bar-grouped", label: "Balken (gruppiert)" },
  { id: "pie", label: "Kreis (Pie)" },
  { id: "doughnut", label: "Ring (Doughnut)" },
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
        flowchart: { htmlLabels: false },
        sequence: { useMaxWidth: false },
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
  if (widthM) meta.width = widthM[1];
  const capM = rest.match(/\bcaption="((?:\\"|[^"])*)"/i);
  if (capM) meta.caption = capM[1].replace(/\\"/g, '"');
  meta.body = lines.slice(1).join("\n");
  return meta;
}

export function upsertSmHeader(code, patch = {}) {
  const current = parseSmHeader(code);
  const style = patch.style && STYLE_MAP.has(patch.style) ? patch.style : current.style;
  const width = patch.width || current.width || "92%";
  const caption = patch.caption !== undefined ? String(patch.caption || "") : current.caption;
  const parts = [`style=${style}`, `width=${width}`];
  if (caption.trim()) parts.push(`caption="${caption.trim().replace(/"/g, '\\"')}"`);
  const body = String(current.body || "").replace(/^\r?\n/, "");
  return `%% sm: ${parts.join(" ")}\n${body}`;
}

function unquoteVal(raw) {
  const s = String(raw || "").trim();
  if ((s.startsWith('"') && s.endsWith('"')) || (s.startsWith("'") && s.endsWith("'"))) {
    return s.slice(1, -1).replace(/\\"/g, '"');
  }
  return s;
}

function parseDeNumber(raw) {
  const s = String(raw ?? "").trim().replace(/\s+/g, "");
  if (!s) return 0;
  // Deutsches Dezimalkomma normalisieren (z.B. 12,5 -> 12.5 oder 1.234,5 -> 1234.5)
  let normalized = s;
  if (s.includes(",") && s.includes(".")) {
    normalized = s.lastIndexOf(",") > s.lastIndexOf(".") ? s.replace(/\./g, "").replace(",", ".") : s.replace(/,/g, "");
  } else if (s.includes(",")) {
    normalized = s.replace(",", ".");
  }
  const n = Number(normalized);
  return Number.isFinite(n) ? n : 0;
}

function splitDataLine(line) {
  if (line.includes("\t")) return line.split("\t").map((c) => c.trim());
  if (line.includes("|")) return line.split("|").map((c) => c.trim());
  if (line.includes(";")) return line.split(";").map((c) => c.trim());
  return line.split(",").map((c) => c.trim());
}

/**
 * Parst einen ```chart-Block nach Spec 029 §4.
 */
export function parseChartBlock(code) {
  const lines = String(code || "").split(/\r?\n/);
  const cfg = {
    type: "bar",
    style: "buchdruck-sw",
    width: "85%",
    title: "",
    caption: "",
    source: "",
    patterns: [],
    clear_label_bg: true,
    center_label: "",
    rows: [],
  };

  let sepIdx = -1;
  for (let i = 0; i < lines.length; i += 1) {
    const t = lines[i].trim();
    if (t === "---") {
      sepIdx = i;
      break;
    }
    if (!t || t.startsWith("#") || t.startsWith("//")) continue;
    const m = t.match(/^([a-zA-ZäöüÄÖÜ_]+)\s*:\s*(.*)$/);
    if (!m) continue;
    const key = m[1].toLowerCase();
    const val = m[2].trim();
    if (key === "typ" || key === "type") cfg.type = unquoteVal(val).toLowerCase();
    else if (key === "stil" || key === "style") cfg.style = unquoteVal(val).toLowerCase();
    else if (key === "breite" || key === "width") cfg.width = unquoteVal(val) || "85%";
    else if (key === "titel" || key === "title") cfg.title = unquoteVal(val);
    else if (key === "unterschrift" || key === "caption") cfg.caption = unquoteVal(val);
    else if (key === "quelle" || key === "source") cfg.source = unquoteVal(val);
    else if (key === "zentrum" || key === "center_label") cfg.center_label = unquoteVal(val);
    else if (key === "labels_freistellen" || key === "clear_label_bg") {
      cfg.clear_label_bg = !/^(false|nein|0|no)$/i.test(unquoteVal(val));
    } else if (key === "muster" || key === "patterns") {
      const inner = val.replace(/^\[|\]$/g, "");
      cfg.patterns = inner
        .split(",")
        .map((p) => unquoteVal(p).trim())
        .filter(Boolean);
    }
  }

  if (sepIdx !== -1) {
    const dataLines = lines
      .slice(sepIdx + 1)
      .map((l) => l.trim())
      .filter((l) => l && !l.startsWith("#") && !l.startsWith("//"));
    cfg.rows = dataLines.map(splitDataLine);
  }
  return cfg;
}

/**
 * Serialisiert eine Chart-Konfiguration zurück in einen lesbaren ```chart-Block.
 */
export function serializeChartBlock(cfg) {
  const q = (s) => `"${String(s || "").replace(/"/g, '\\"')}"`;
  const lines = [
    `typ: ${cfg.type || "bar"}`,
    `stil: ${cfg.style || "buchdruck-sw"}`,
    `breite: ${cfg.width || "85%"}`,
  ];
  if (cfg.title && cfg.title.trim()) lines.push(`titel: ${q(cfg.title.trim())}`);
  if (cfg.caption && cfg.caption.trim()) lines.push(`unterschrift: ${q(cfg.caption.trim())}`);
  if (cfg.source && cfg.source.trim()) lines.push(`quelle: ${cfg.source.trim()}`);
  if (Array.isArray(cfg.patterns) && cfg.patterns.length > 0) {
    lines.push(`muster: [${cfg.patterns.join(", ")}]`);
  }
  lines.push(`labels_freistellen: ${cfg.clear_label_bg === false ? "false" : "true"}`);
  if (cfg.center_label && cfg.center_label.trim()) lines.push(`zentrum: ${q(cfg.center_label.trim())}`);

  if (!cfg.source?.trim() && Array.isArray(cfg.rows) && cfg.rows.length > 0) {
    lines.push("---");
    for (const r of cfg.rows) {
      lines.push(r.map((c) => String(c ?? "").trim()).join(" ; "));
    }
  }
  return lines.join("\n");
}

function rowsToChartSeries(rows) {
  if (!Array.isArray(rows) || rows.length < 2) {
    return { labels: [], series: [] };
  }
  const header = rows[0] || [];
  const body = rows.slice(1).filter((r) => Array.isArray(r) && r.some((c) => String(c ?? "").trim() !== ""));
  const labels = body.map((r) => String(r[0] ?? "").trim());
  const seriesCount = Math.max(1, header.length - 1);
  const series = [];
  for (let c = 1; c <= seriesCount; c += 1) {
    series.push({
      name: String(header[c] ?? `Reihe ${c}`).trim(),
      values: body.map((r) => parseDeNumber(r[c])),
    });
  }
  return { labels, series };
}

function escapeTypstBrackets(str) {
  return String(str || "").replace(/\]/g, "\\]");
}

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
  if (!f || f === "none" || f === "transparent" || f.startsWith("url(")) return true;
  if (f === "#fff" || f === "#ffffff" || f === "white") return true;
  if (f === "#000" || f === "#000000" || f === "black") return true;
  if (f === "#f4f4f4" || f === "#f9f9f9" || f === "#fafafa") return true;
  return false;
}

export function applyHatchStyleToSvg(svgText) {
  const svg = String(svgText || "");
  if (typeof DOMParser === "undefined") {
    return svg.replace(/(<svg[^>]*>)/i, `$1${HATCH_DEFS}`);
  }
  try {
    const doc = new DOMParser().parseFromString(svg, "image/svg+xml");
    const root = doc.documentElement;
    if (!root || root.tagName.toLowerCase() !== "svg") return svg;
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
        if (!el.getAttribute("stroke-width")) el.setAttribute("stroke-width", "1.2");
        if (styleFillM) {
          const cleaned = styleAttr
            .replace(/fill\s*:\s*[^;]+;?/gi, `fill: ${pat};`)
            .replace(/stroke\s*:\s*[^;]+;?/gi, "stroke: #111111;");
          el.setAttribute("style", cleaned);
        }
      }
    }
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
  if (cfg.themeVariables) initObj.themeVariables = cfg.themeVariables;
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
  if (meta.style === "schraffur-sw") svg = applyHatchStyleToSvg(svg);
  return { svg, meta };
}

function buildCardHeader(headerEl, language, labelText, code, widgetCtx, showMermaidStyle) {
  if (!headerEl || !widgetCtx) return;
  headerEl.innerHTML = "";
  const left = document.createElement("span");
  left.className = "cm-block-widget-lang";
  left.textContent = labelText;

  const right = document.createElement("div");
  right.className = "cm-mermaid-head-actions";

  const editBtn = document.createElement("button");
  editBtn.type = "button";
  editBtn.className = "cm-block-widget-edit";
  editBtn.textContent = "Bearbeiten";
  editBtn.title = "In der Diagramm- & Daten-Werkstatt bearbeiten";
  editBtn.addEventListener("mousedown", (e) => {
    e.preventDefault();
    e.stopPropagation();
  });
  editBtn.addEventListener("click", (e) => {
    e.preventDefault();
    e.stopPropagation();
    window.dispatchEvent(
      new CustomEvent("sm:open-diagram-workshop", {
        detail: { language, code, onApply: widgetCtx.replaceCode },
      }),
    );
  });
  right.append(editBtn);

  if (showMermaidStyle) {
    const meta = parseSmHeader(code);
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
      widgetCtx.replaceCode(upsertSmHeader(code, { style: styleSelect.value }));
    });
    right.append(styleSelect);
  }

  const codeBtn = document.createElement("button");
  codeBtn.type = "button";
  codeBtn.className = "cm-block-widget-edit";
  codeBtn.textContent = "</> Code";
  codeBtn.title = "Quelltext anzeigen";
  codeBtn.addEventListener("mousedown", (e) => {
    e.preventDefault();
    e.stopPropagation();
  });
  codeBtn.addEventListener("click", (e) => {
    e.preventDefault();
    e.stopPropagation();
    widgetCtx.focusCode();
  });

  right.append(codeBtn);
  headerEl.append(left, right);
}

export async function register(ctx) {
  let chartWasmPromise = null;

  async function getChartWasm() {
    if (!chartWasmPromise) {
      chartWasmPromise = ctx.wasm.load("buchdiagramm.wasm").catch((err) => {
        chartWasmPromise = null;
        throw err;
      });
    }
    return chartWasmPromise;
  }

  async function resolveChartRows(cfg) {
    if (cfg.source && cfg.source.trim() && ctx.project?.readCsv) {
      try {
        const csv = await ctx.project.readCsv(cfg.source.trim());
        if (csv && Array.isArray(csv.rows) && csv.rows.length > 0) {
          return csv.rows;
        }
      } catch (err) {
        throw new Error(`CSV-Quelle "${cfg.source}" nicht lesbar: ${err.message || err}`);
      }
    }
    return cfg.rows || [];
  }

  async function renderChartSvgFromConfig(cfg, rowsOverride = null) {
    const handle = await getChartWasm();
    const rows = rowsOverride || (await resolveChartRows(cfg));
    const { labels, series } = rowsToChartSeries(rows);
    const resp = handle.callJson("render_chart", {
      type: cfg.type || "bar",
      style: cfg.style || "buchdruck-sw",
      title: cfg.title || undefined,
      width: 560,
      height: 340,
      labels,
      patterns: Array.isArray(cfg.patterns) && cfg.patterns.length > 0 ? cfg.patterns : undefined,
      clear_label_bg: cfg.clear_label_bg !== false,
      show_values: true,
      center_label: cfg.center_label || undefined,
      series,
    });
    if (!resp?.ok) {
      throw new Error(resp?.error || "Unbekannter WASM-Fehler in buchdiagramm.wasm");
    }
    return { svg: normalizeSvgForTypst(resp.svg), meta: cfg, warnings: resp.warnings || [] };
  }

  async function renderChartSvgFromCode(code) {
    const cfg = parseChartBlock(code);
    return renderChartSvgFromConfig(cfg);
  }

  window.__smMermaidWorkshop = {
    styles: STYLES,
    chartTypes: CHART_TYPES,
    chartPatterns: CHART_PATTERNS,
    parseSmHeader,
    upsertSmHeader,
    applyHatchStyleToSvg,
    parseChartBlock,
    serializeChartBlock,
    async renderPreviewSvg(code) {
      const { svg } = await renderSvg(code);
      return svg;
    },
    async renderChartSvg(cfgOrCode, rowsOverride = null) {
      const res =
        typeof cfgOrCode === "string"
          ? await renderChartSvgFromCode(cfgOrCode)
          : await renderChartSvgFromConfig(cfgOrCode, rowsOverride);
      return res;
    },
  };

  const disposeMermaidWidget = ctx.editor.registerBlockWidget({
    language: "mermaid",
    render(code, container, widgetCtx) {
      const meta = parseSmHeader(code);
      buildCardHeader(
        widgetCtx?.headerEl,
        "mermaid",
        meta.caption ? `mermaid · ${meta.caption}` : "mermaid",
        code,
        widgetCtx,
        true,
      );
      container.innerHTML = '<div class="cm-block-widget-status">Diagramm wird gerendert…</div>';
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
        .finally(() => widgetCtx?.requestMeasure?.());
    },
  });

  const disposeChartWidget = ctx.editor.registerBlockWidget({
    language: "chart",
    render(code, container, widgetCtx) {
      const cfg = parseChartBlock(code);
      buildCardHeader(
        widgetCtx?.headerEl,
        "chart",
        cfg.caption ? `chart · ${cfg.caption}` : `chart · ${cfg.type}`,
        code,
        widgetCtx,
        false,
      );
      container.innerHTML = '<div class="cm-block-widget-status">Buchdruck-Diagramm wird gerendert…</div>';
      return renderChartSvgFromConfig(cfg)
        .then(({ svg }) => {
          container.innerHTML = svg;
        })
        .catch((err) => {
          container.innerHTML = "";
          const errBox = document.createElement("div");
          errBox.className = "cm-block-widget-error";
          errBox.textContent = `Buchdiagramm-Fehler: ${err.message || err}`;
          container.appendChild(errBox);
        })
        .finally(() => widgetCtx?.requestMeasure?.());
    },
  });

  ctx.commands.register({
    id: "mermaid.openWorkshop",
    title: "Diagramm- & Daten-Werkstatt öffnen",
    run() {
      window.dispatchEvent(new CustomEvent("sm:open-diagram-workshop", { detail: {} }));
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
    let mermaidIdx = 0;
    let chartIdx = 0;
    for (const chapter of job.chapters) {
      // 1. ```mermaid-Blöcke
      MERMAID_BLOCK_RE.lastIndex = 0;
      const mMatches = [...chapter.content.matchAll(MERMAID_BLOCK_RE)];
      if (mMatches.length > 0) {
        let updated = "";
        let cursor = 0;
        for (const m of mMatches) {
          updated += chapter.content.slice(cursor, m.index);
          mermaidIdx += 1;
          const assetRel = `_sm_gen/mermaid_${mermaidIdx}.svg`;
          try {
            const { svg, meta } = await renderSvg(m[1]);
            job.assets[assetRel] = svg;
            const width = meta.width || "92%";
            updated += meta.caption?.trim()
              ? `#figure(image("/${assetRel}", width: ${width}), caption: [${escapeTypstBrackets(meta.caption.trim())}])`
              : `#figure(image("/${assetRel}", width: ${width}))`;
          } catch (err) {
            ctx.notify(`Mermaid-Export-Hinweis (${chapter.file}): ${err.message || err}`, true);
            updated += m[0];
          }
          cursor = m.index + m[0].length;
        }
        updated += chapter.content.slice(cursor);
        chapter.content = updated;
      }

      // 2. ```chart-Blöcke (buchdiagramm.wasm)
      CHART_BLOCK_RE.lastIndex = 0;
      const cMatches = [...chapter.content.matchAll(CHART_BLOCK_RE)];
      if (cMatches.length > 0) {
        let updated = "";
        let cursor = 0;
        for (const m of cMatches) {
          updated += chapter.content.slice(cursor, m.index);
          chartIdx += 1;
          const assetRel = `_sm_gen/chart_${chartIdx}.svg`;
          try {
            const { svg, meta } = await renderChartSvgFromCode(m[1]);
            job.assets[assetRel] = svg;
            const width = meta.width || "85%";
            updated += meta.caption?.trim()
              ? `#figure(image("/${assetRel}", width: ${width}), caption: [${escapeTypstBrackets(meta.caption.trim())}])`
              : `#figure(image("/${assetRel}", width: ${width}))`;
          } catch (err) {
            ctx.notify(`Buchdiagramm-Export-Hinweis (${chapter.file}): ${err.message || err}`, true);
            updated += m[0];
          }
          cursor = m.index + m[0].length;
        }
        updated += chapter.content.slice(cursor);
        chapter.content = updated;
      }
    }
    return job;
  });

  return () => {
    disposeMermaidWidget();
    disposeChartWidget();
    disposeExport();
    if (window.__smMermaidWorkshop) {
      delete window.__smMermaidWorkshop;
    }
  };
}
