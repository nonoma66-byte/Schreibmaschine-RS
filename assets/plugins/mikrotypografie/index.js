const ZWNJ = "\u200c";

const FUGE_WORDS = new Map([
  ["Auflage", `Auf${ZWNJ}lage`],
  ["auflage", `auf${ZWNJ}lage`],
  ["Aufführung", `Auf${ZWNJ}führung`],
  ["aufführung", `auf${ZWNJ}führung`],
  ["aufessen", `auf${ZWNJ}essen`],
  ["Kauffrau", `Kauf${ZWNJ}frau`],
  ["kauffrau", `kauf${ZWNJ}frau`],
  ["Kaufleute", `Kauf${ZWNJ}leute`],
  ["Dorffest", `Dorf${ZWNJ}fest`],
  ["dorffest", `dorf${ZWNJ}fest`],
  ["Schilfinsel", `Schilf${ZWNJ}insel`],
  ["schilfinsel", `schilf${ZWNJ}insel`],
  ["Schifffahrt", `Schiff${ZWNJ}fahrt`],
  ["schifffahrt", `schiff${ZWNJ}fahrt`],
  ["Stofffetzen", `Stoff${ZWNJ}fetzen`],
  ["Prüffrist", `Prüf${ZWNJ}frist`],
  ["Tiefbau", `Tief${ZWNJ}bau`],
]);

const FUGE_RE = new RegExp(`\\b(${[...FUGE_WORDS.keys()].join("|")})\\b`, "g");
const ITALIC_FOOTNOTE_RE = /([“«]?_)#footnote\[/g;

function normalizeKernValue(raw) {
  if (raw === false || raw === 0) return "";
  const s = String(raw ?? "0.14em").trim();
  if (!s || s === "0" || s === "0em" || s === "0pt") return "";
  return /^[0-9.]+(?:em|pt|px|mm)$/.test(s) ? s : "0.14em";
}

function transformProseForStaging(segment, { italicKern, enableNerdZwnj }) {
  let out = segment;
  if (italicKern) {
    out = out.replace(ITALIC_FOOTNOTE_RE, `$1#h(${italicKern}, weak: false)#footnote[`);
  }
  if (enableNerdZwnj) {
    out = out.replace(FUGE_RE, (m) => FUGE_WORDS.get(m) || m);
  }
  return out;
}

/**
 * Wendet rein optische Export-Staging-Regeln (Spec 028 Gruppe 7 & 8) an,
 * ohne die Original-`.typ`-Manuskriptdatei anzutasten.
 * Codeblöcke (```...```) und Inline-Code (`...`) bleiben unberührt.
 */
export function applyStagingMicrotypo(input, options = {}) {
  const italicKern = normalizeKernValue(options.footnote_italic_kern);
  const enableNerdZwnj = Boolean(options.enableNerdZwnj);
  if (!italicKern && !enableNerdZwnj) return input;

  const tokenRegex = /(```[\s\S]*?```|`[^`\n]*`)/g;
  let out = "";
  let lastIndex = 0;
  let match;

  while ((match = tokenRegex.exec(input)) !== null) {
    if (match.index > lastIndex) {
      out += transformProseForStaging(input.slice(lastIndex, match.index), {
        italicKern,
        enableNerdZwnj,
      });
    }
    out += match[0];
    lastIndex = match.index + match[0].length;
  }
  if (lastIndex < input.length) {
    out += transformProseForStaging(input.slice(lastIndex), {
      italicKern,
      enableNerdZwnj,
    });
  }
  return out;
}

export async function register(ctx) {
  ctx.commands.register({
    id: "mikrotypografie.applyDocument",
    title: "Mikrotypografie v2 prüfen (Lektorat öffnen)",
    shortcut: "Mod-Shift-M",
    run() {
      if (typeof ctx.ui?.openLektoratTab === "function") {
        ctx.ui.openLektoratTab("microtypo");
        return;
      }
      ctx.notify("Mikrotypografie-Tab ist im Lektorat verfügbar.");
    },
  });

  const disposeExport = ctx.export.beforeCompile(async (job) => {
    let cfg = {};
    try {
      cfg = (await ctx.config.read()) || {};
    } catch {
      cfg = {};
    }
    const m = cfg.mikrotypografie || cfg;
    const enableNerdZwnj = m.profile === "feinsatz" || Boolean(m.groups?.nerd);
    const footnote_italic_kern =
      job?.overrides?.footnote_italic_kern ?? m.footnote_italic_kern ?? "0.14em";

    const chapters = (job?.chapters || []).map((ch) => {
      const nextContent = applyStagingMicrotypo(ch.content || "", {
        footnote_italic_kern,
        enableNerdZwnj,
      });
      return nextContent === ch.content ? ch : { ...ch, content: nextContent };
    });
    return { ...job, chapters };
  });

  return () => {
    if (typeof disposeExport === "function") disposeExport();
  };
}
