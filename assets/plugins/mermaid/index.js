const MERMAID_BLOCK_RE = /```mermaid[ \t]*\r?\n([\s\S]*?)\r?\n```/g;

const EXAMPLE_DIAGRAM = `\`\`\`mermaid
flowchart LR
    A[Idee] --> B[Entwurf]
    B --> C[Lektorat]
    C --> D[Buch-PDF]
\`\`\``;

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

async function renderSvg(code) {
  const mermaid = await loadMermaidRuntime();
  renderSeq += 1;
  const id = `sm-mermaid-${renderSeq}`;
  const result = await mermaid.render(id, code.trim());
  const svg = typeof result === "string" ? result : result.svg;
  return normalizeSvgForTypst(svg);
}

export async function register(ctx) {
  const disposeWidget = ctx.editor.registerBlockWidget({
    language: "mermaid",
    render(code, container) {
      container.innerHTML = "";
      const placeholder = document.createElement("div");
      placeholder.className = "cm-block-widget-status";
      placeholder.textContent = "Diagramm wird gerendert…";
      container.appendChild(placeholder);

      renderSvg(code)
        .then((svg) => {
          container.innerHTML = svg;
        })
        .catch((err) => {
          container.innerHTML = "";
          const errBox = document.createElement("div");
          errBox.className = "cm-block-widget-error";
          errBox.textContent = `Mermaid-Fehler: ${err.message || err}`;
          container.appendChild(errBox);
        });
    },
  });

  ctx.commands.register({
    id: "mermaid.insertExample",
    title: "Mermaid-Diagramm einfügen",
    run() {
      ctx.editor.insert(`\n${EXAMPLE_DIAGRAM}\n`);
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
          const svg = await renderSvg(m[1]);
          job.assets[assetRel] = svg;
          updated += `#figure(image("/${assetRel}", width: 92%))`;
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
  };
}
