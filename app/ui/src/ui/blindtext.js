/**
 * Blindtext-Generator & editierbare Vorlagen-Verwaltung (Spec 022 §3):
 * Klassisches Lorem Ipsum, deutscher Prosa-Blindtext, Prosa-Typst-Muster
 * sowie eigene Benutzervorlagen (Plaintext-TOML in plugin_configs/blindtext.toml).
 */

export const BLINDTEXT_LOREM = `Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.

Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.`;

export const BLINDTEXT_GERMAN = `Am späten Nachmittag zog ein leiser Regen über die Dächer der Altstadt, während im Arbeitszimmer nur das gleichmäßige Ticken der Standuhr zu hören war. Auf dem Schreibtisch lagen aufgeschlagene Briefe, ein schmales Notizbuch mit verblasster Tinte und der frische Entwurf des dritten Kapitels.

Wer mit Ruhe schreibt, bemerkt bald, dass jedes gute Buch nicht aus großen Effekten lebt, sondern aus klaren Sätzen, stimmigen Übergängen und dem Mut, überflüssige Wörter wieder zu streichen. Genau dafür ist dieser ruhige Raum zwischen Papier, Rand und Gedanke gemacht.`;

export const BLINDTEXT_PROSA_TYPST = `= Musterkapitel: Typografie & Satz

Dies ist ein *fetter* und ein _kursiver_ Testabsatz mit einer kurzen Fußnote#footnote[Hier steht der erläuternde Text der Beispielfußnote.]. So lassen sich Preset, Schriftart und Durchschuss auf einen Blick prüfen.

- Erster Punkt einer schlichten Aufzählung
- Zweiter Punkt mit etwas längerem Fließtext zur Umbruchkontrolle
- Dritter Punkt mit gesperrter Betonung: #gesperrt[Wortabstand]

#infobox(titel: "Beispiel-Hinweis", variante: "tipp", stil: "linie")[
  Dieser Hinweisblock zeigt die aktuelle Gestaltung von Infoboxen im gewählten Layout-Preset.
]

#tabelle(
  columns: 3,
  stil: "booktabs",
  zebra: true,
  titel: [Beispieltabelle im Booktabs-Stil],
  [*Position*], [*Bezeichnung*], [*Wert*],
  [1], [Satzspiegel A5], [148 × 210 mm],
  [2], [Durchschuss], [1.45 em],
)
`;

export const DEFAULT_BLINDTEXT_PRESETS = [
  { id: "lorem", name: "Lorem Ipsum", builtin: true, text: BLINDTEXT_LOREM },
  { id: "german", name: "Deutscher Fließtext", builtin: true, text: BLINDTEXT_GERMAN },
  { id: "typst", name: "Prosa-Typst-Muster", builtin: true, text: BLINDTEXT_PROSA_TYPST },
];

export function repeatBlindtext(text, repeats = 1) {
  const clean = String(text ?? "").trim();
  const count = Math.max(1, Math.min(10, Math.floor(Number(repeats) || 1)));
  if (!clean || count <= 1) return clean;
  return Array.from({ length: count }, () => clean).join("\n\n");
}

function cloneDefaults() {
  return DEFAULT_BLINDTEXT_PRESETS.map((p) => ({ ...p }));
}

function slugifyId(name) {
  const base = String(name || "")
    .toLowerCase()
    .replace(/ä/g, "ae")
    .replace(/ö/g, "oe")
    .replace(/ü/g, "ue")
    .replace(/ß/g, "ss")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return base || `vorlage-${Date.now()}`;
}

export function createBlindtextStore({ readConfig, writeConfig } = {}) {
  let presets = cloneDefaults();

  async function persist() {
    if (typeof writeConfig !== "function") return;
    await writeConfig("blindtext", {
      presets: presets.map((p) => ({
        id: p.id,
        name: p.name,
        builtin: Boolean(p.builtin),
        text: p.text,
      })),
    });
  }

  async function load() {
    const merged = cloneDefaults();
    if (typeof readConfig === "function") {
      try {
        const cfg = await readConfig("blindtext");
        const saved = Array.isArray(cfg?.presets) ? cfg.presets : [];
        for (const item of saved) {
          if (!item || typeof item.id !== "string" || typeof item.text !== "string") continue;
          const idx = merged.findIndex((p) => p.id === item.id);
          if (idx >= 0) {
            merged[idx] = {
              ...merged[idx],
              name: typeof item.name === "string" && item.name.trim() ? item.name.trim() : merged[idx].name,
              text: item.text,
            };
          } else {
            merged.push({
              id: item.id,
              name: typeof item.name === "string" && item.name.trim() ? item.name.trim() : item.id,
              builtin: false,
              text: item.text,
            });
          }
        }
      } catch {
        // Fallback auf eingebaute Standardvorlagen
      }
    }
    presets = merged;
    return list();
  }

  function list() {
    return presets.map((p) => ({ ...p }));
  }

  function get(id) {
    const found = presets.find((p) => p.id === id) || presets[0];
    return found ? { ...found } : null;
  }

  async function savePreset({ id, name, text }) {
    const idx = presets.findIndex((p) => p.id === id);
    if (idx < 0) return null;
    const prev = presets[idx];
    presets[idx] = {
      ...prev,
      name: prev.builtin ? prev.name : (String(name || "").trim() || prev.name),
      text: String(text ?? ""),
    };
    await persist();
    return { ...presets[idx] };
  }

  async function resetPreset(id) {
    const def = DEFAULT_BLINDTEXT_PRESETS.find((p) => p.id === id);
    if (!def) return null;
    const idx = presets.findIndex((p) => p.id === id);
    if (idx >= 0) presets[idx] = { ...def };
    else presets.push({ ...def });
    await persist();
    return { ...def };
  }

  async function createPreset(name, text = "") {
    const cleanName = String(name || "").trim() || "Eigene Vorlage";
    let id = slugifyId(cleanName);
    let suffix = 2;
    while (presets.some((p) => p.id === id)) {
      id = `${slugifyId(cleanName)}-${suffix}`;
      suffix += 1;
    }
    const created = { id, name: cleanName, builtin: false, text: String(text ?? "") };
    presets.push(created);
    await persist();
    return { ...created };
  }

  async function deletePreset(id) {
    const target = presets.find((p) => p.id === id);
    if (!target || target.builtin) return false;
    presets = presets.filter((p) => p.id !== id);
    await persist();
    return true;
  }

  return {
    load,
    list,
    get,
    savePreset,
    resetPreset,
    createPreset,
    deletePreset,
  };
}
