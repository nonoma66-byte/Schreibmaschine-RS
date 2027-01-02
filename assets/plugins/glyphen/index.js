const BASE_GLYPHS = [
  // Leerzeichen & Trennung
  { char: "~", label: "°", code: "00A0", name: "Festes Leerzeichen (Typst ~ / NBSP)", category: "leerzeichen" },
  { char: "\u00A0", label: "°", code: "U+00A0", name: "Festes Leerzeichen Unicode (NBSP / no-break space)", category: "leerzeichen" },
  { char: "\u202F", label: "·", code: "202F", name: "Schmales festes Leerzeichen (narrow no-break space)", category: "leerzeichen" },
  { char: "-?", label: "¬", code: "00AD", name: "Bedingter Trenner (Typst -? / soft hyphen)", category: "leerzeichen" },
  { char: "\u00AD", label: "¬", code: "U+00AD", name: "Bedingter Trenner Unicode (soft hyphen)", category: "leerzeichen" },
  { char: "\u2011", label: "‑", code: "2011", name: "Geschützter Bindestrich (non-breaking hyphen)", category: "leerzeichen" },

  // Typografie
  { char: "„", code: "201E", name: "Deutsches Anführungszeichen unten (double low-9 quote)", category: "typografie" },
  { char: "“", code: "201C", name: "Anführungszeichen oben (left double quote)", category: "typografie" },
  { char: "‚", code: "201A", name: "Einfaches Anführungszeichen unten (single low-9 quote)", category: "typografie" },
  { char: "‘", code: "2018", name: "Einfaches Anführungszeichen oben (left single quote)", category: "typografie" },
  { char: "»", code: "00BB", name: "Guillemet rechts (right double angle quote)", category: "typografie", alsoCategories: ["franzoesisch"] },
  { char: "«", code: "00AB", name: "Guillemet links (left double angle quote)", category: "typografie", alsoCategories: ["franzoesisch"] },
  { char: "–", code: "2013", name: "Gedankenstrich / Halbgeviertstrich (en dash)", category: "typografie" },
  { char: "—", code: "2014", name: "Geviertstrich (em dash)", category: "typografie" },
  { char: "…", code: "2026", name: "Auslassungspunkte (horizontal ellipsis)", category: "typografie" },
  { char: "§", code: "00A7", name: "Paragrafenzeichen (section sign)", category: "typografie" },
  { char: "†", code: "2020", name: "Kreuz / Obelus (dagger)", category: "typografie" },
  { char: "‡", code: "2021", name: "Doppelkreuz (double dagger)", category: "typografie" },
  { char: "¶", code: "00B6", name: "Alinea / Absatzzeichen (pilcrow)", category: "typografie", alsoCategories: ["historisch"] },
  { char: "•", code: "2022", name: "Aufzählungspunkt (bullet)", category: "typografie" },
  { char: "·", code: "00B7", name: "Mittelpunkt (middle dot)", category: "typografie" },

  // Historisch & Buchsatz
  { char: "Ↄ", code: "2183", name: "Umgedrehtes römisches C / Claudianisches Antisigma (roman numeral reversed one hundred)", category: "historisch" },
  { char: "ↀ", code: "2180", name: "Römisches Apostrophus 1000 (roman numeral one thousand c d)", category: "historisch" },
  { char: "ↁ", code: "2181", name: "Römisches Zeichen 5000 (roman numeral five thousand)", category: "historisch" },
  { char: "ↂ", code: "2182", name: "Römisches Zeichen 10000 (roman numeral ten thousand)", category: "historisch" },
  { char: "ſ", code: "017F", name: "Langes s (latin small letter long s)", category: "historisch" },
  { char: "u\u0364", code: "0075+0364", name: "Übergeschriebenes e auf u (uͤ, mittelhochdeutsch)", category: "historisch" },
  { char: "u\u0366", code: "0075+0366", name: "Übergeschriebenes o auf u (uͦ, mittelhochdeutsch)", category: "historisch" },
  { char: "o\u0364", code: "006F+0364", name: "Übergeschriebenes e auf o (oͤ, historischer Umlaut)", category: "historisch" },
  { char: "a\u0364", code: "0061+0364", name: "Übergeschriebenes e auf a (aͤ, historischer Umlaut)", category: "historisch" },
  { char: "ů", code: "016F", name: "u mit Ring / Kroužek (ů, mittelhochdeutsch hůnern)", category: "historisch", alsoCategories: ["tschechisch"] },
  { char: "[…]", code: "2026", name: "Editions-Auslassung (eckige Klammern)", category: "historisch" },
  { char: "|", code: "007C", name: "Zeilen-/Seitenumbruch-Trenner (Editionszeichen)", category: "historisch" },
  { char: "☞", code: "261E", name: "Zeigehand / Manicula (white right pointing index)", category: "historisch" },
  { char: "❦", code: "2766", name: "Blatt / Fleuron / Aldusblatt (floral heart)", category: "historisch" },
  { char: "æ", code: "00E6", name: "Ligatur ae klein (latin small letter ae)", category: "historisch", alsoCategories: ["nordisch"] },
  { char: "œ", code: "0153", name: "Ligatur oe klein (latin small ligature oe)", category: "historisch", alsoCategories: ["franzoesisch"] },
  { char: "Æ", code: "00C6", name: "Ligatur AE groß (latin capital letter ae)", category: "historisch", alsoCategories: ["nordisch"] },
  { char: "Œ", code: "0152", name: "Ligatur OE groß (latin capital ligature oe)", category: "historisch", alsoCategories: ["franzoesisch"] },

  // Nordisch (Dänisch, Norwegisch, Schwedisch, Isländisch, Färöisch)
  { char: "ø", code: "00F8", name: "Durchgestrichenes o klein / Nordisch, Dänisch, Norwegisch, Søren (latin small letter o with stroke)", category: "nordisch" },
  { char: "Ø", code: "00D8", name: "Durchgestrichenes O groß / Nordisch, Dänisch, Norwegisch (latin capital letter o with stroke)", category: "nordisch" },
  { char: "å", code: "00E5", name: "a mit Ring / Skandinavisch, Nordisch (latin small letter a with ring above)", category: "nordisch" },
  { char: "Å", code: "00C5", name: "A mit Ring / Skandinavisch, Nordisch (latin capital letter a with ring above)", category: "nordisch" },
  { char: "ð", code: "00F0", name: "Eth klein / Isländisch, Färöisch, Nordisch (latin small letter eth)", category: "nordisch" },
  { char: "Ð", code: "00D0", name: "Eth groß / Isländisch, Färöisch, Nordisch (latin capital letter eth)", category: "nordisch" },
  { char: "þ", code: "00FE", name: "Thorn klein / Isländisch, Nordisch (latin small letter thorn)", category: "nordisch" },
  { char: "Þ", code: "00DE", name: "Thorn groß / Isländisch, Nordisch (latin capital letter thorn)", category: "nordisch" },
  { char: "á", code: "00E1", name: "a mit Akut klein / Nordisch, Tschechisch (latin small letter a with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "Á", code: "00C1", name: "A mit Akut groß / Nordisch, Tschechisch (latin capital letter a with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "í", code: "00ED", name: "i mit Akut klein / Nordisch, Tschechisch (latin small letter i with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "Í", code: "00CD", name: "I mit Akut groß / Nordisch, Tschechisch (latin capital letter i with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "ó", code: "00F3", name: "o mit Akut klein / Nordisch, Tschechisch (latin small letter o with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "Ó", code: "00D3", name: "O mit Akut groß / Nordisch, Tschechisch (latin capital letter o with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "ú", code: "00FA", name: "u mit Akut klein / Nordisch, Tschechisch (latin small letter u with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "Ú", code: "00DA", name: "U mit Akut groß / Nordisch, Tschechisch (latin capital letter u with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "ý", code: "00FD", name: "y mit Akut klein / Nordisch, Tschechisch (latin small letter y with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },
  { char: "Ý", code: "00DD", name: "Y mit Akut groß / Nordisch, Tschechisch (latin capital letter y with acute)", category: "nordisch", alsoCategories: ["tschechisch"] },

  // Französisch
  { char: "é", code: "00E9", name: "e mit Akut / Accent aigu klein (latin small letter e with acute)", category: "franzoesisch", alsoCategories: ["tschechisch"] },
  { char: "É", code: "00C9", name: "E mit Akut / Accent aigu groß (latin capital letter e with acute)", category: "franzoesisch", alsoCategories: ["tschechisch"] },
  { char: "è", code: "00E8", name: "e mit Gravis / Accent grave klein (latin small letter e with grave)", category: "franzoesisch" },
  { char: "È", code: "00C8", name: "E mit Gravis / Accent grave groß (latin capital letter e with grave)", category: "franzoesisch" },
  { char: "ê", code: "00EA", name: "e mit Zirkumflex klein (latin small letter e with circumflex)", category: "franzoesisch" },
  { char: "Ê", code: "00CA", name: "E mit Zirkumflex groß (latin capital letter e with circumflex)", category: "franzoesisch" },
  { char: "ë", code: "00EB", name: "e mit Trema klein (latin small letter e with diaeresis)", category: "franzoesisch" },
  { char: "Ë", code: "00CB", name: "E mit Trema groß (latin capital letter e with diaeresis)", category: "franzoesisch" },
  { char: "à", code: "00E0", name: "a mit Gravis klein (latin small letter a with grave)", category: "franzoesisch" },
  { char: "À", code: "00C0", name: "A mit Gravis groß (latin capital letter a with grave)", category: "franzoesisch" },
  { char: "â", code: "00E2", name: "a mit Zirkumflex klein (latin small letter a with circumflex)", category: "franzoesisch" },
  { char: "Â", code: "00C2", name: "A mit Zirkumflex groß (latin capital letter a with circumflex)", category: "franzoesisch" },
  { char: "ç", code: "00E7", name: "c mit Cedille klein (latin small letter c with cedilla)", category: "franzoesisch" },
  { char: "Ç", code: "00C7", name: "C mit Cedille groß (latin capital letter c with cedilla)", category: "franzoesisch" },
  { char: "î", code: "00EE", name: "i mit Zirkumflex klein (latin small letter i with circumflex)", category: "franzoesisch" },
  { char: "Î", code: "00CE", name: "I mit Zirkumflex groß (latin capital letter i with circumflex)", category: "franzoesisch" },
  { char: "ï", code: "00EF", name: "i mit Trema klein (latin small letter i with diaeresis)", category: "franzoesisch" },
  { char: "Ï", code: "00CF", name: "I mit Trema groß (latin capital letter i with diaeresis)", category: "franzoesisch" },
  { char: "ô", code: "00F4", name: "o mit Zirkumflex klein (latin small letter o with circumflex)", category: "franzoesisch" },
  { char: "Ô", code: "00D4", name: "O mit Zirkumflex groß (latin capital letter o with circumflex)", category: "franzoesisch" },
  { char: "ù", code: "00F9", name: "u mit Gravis klein (latin small letter u with grave)", category: "franzoesisch" },
  { char: "Ù", code: "00D9", name: "U mit Gravis groß (latin capital letter u with grave)", category: "franzoesisch" },
  { char: "û", code: "00FB", name: "u mit Zirkumflex klein (latin small letter u with circumflex)", category: "franzoesisch" },
  { char: "Û", code: "00DB", name: "U mit Zirkumflex groß (latin capital letter u with circumflex)", category: "franzoesisch" },
  { char: "ÿ", code: "00FF", name: "y mit Trema klein (latin small letter y with diaeresis)", category: "franzoesisch" },
  { char: "Ÿ", code: "0178", name: "Y mit Trema groß (latin capital letter y with diaeresis)", category: "franzoesisch" },

  // Tschechisch
  { char: "č", code: "010D", name: "c mit Hatschek klein / Tschechisch (latin small letter c with caron)", category: "tschechisch" },
  { char: "Č", code: "010C", name: "C mit Hatschek groß / Tschechisch (latin capital letter c with caron)", category: "tschechisch" },
  { char: "ď", code: "010F", name: "d mit Hatschek klein / Tschechisch (latin small letter d with caron)", category: "tschechisch" },
  { char: "Ď", code: "010E", name: "D mit Hatschek groß / Tschechisch (latin capital letter d with caron)", category: "tschechisch" },
  { char: "ě", code: "011B", name: "e mit Hatschek klein / Tschechisch (latin small letter e with caron)", category: "tschechisch" },
  { char: "Ě", code: "011A", name: "E mit Hatschek groß / Tschechisch (latin capital letter e with caron)", category: "tschechisch" },
  { char: "ň", code: "0148", name: "n mit Hatschek klein / Tschechisch (latin small letter n with caron)", category: "tschechisch" },
  { char: "Ň", code: "0147", name: "N mit Hatschek groß / Tschechisch (latin capital letter n with caron)", category: "tschechisch" },
  { char: "ř", code: "0159", name: "r mit Hatschek klein / Tschechisch, Dvořák (latin small letter r with caron)", category: "tschechisch" },
  { char: "Ř", code: "0158", name: "R mit Hatschek groß / Tschechisch (latin capital letter r with caron)", category: "tschechisch" },
  { char: "š", code: "0161", name: "s mit Hatschek klein / Tschechisch (latin small letter s with caron)", category: "tschechisch" },
  { char: "Š", code: "0160", name: "S mit Hatschek groß / Tschechisch (latin capital letter s with caron)", category: "tschechisch" },
  { char: "ť", code: "0165", name: "t mit Hatschek klein / Tschechisch (latin small letter t with caron)", category: "tschechisch" },
  { char: "Ť", code: "0164", name: "T mit Hatschek groß / Tschechisch (latin capital letter t with caron)", category: "tschechisch" },
  { char: "ž", code: "017E", name: "z mit Hatschek klein / Tschechisch (latin small letter z with caron)", category: "tschechisch" },
  { char: "Ž", code: "017D", name: "Z mit Hatschek groß / Tschechisch (latin capital letter z with caron)", category: "tschechisch" },
  { char: "ů", code: "016F", name: "u mit Ring klein / Tschechisch (latin small letter u with ring above)", category: "tschechisch" },
  { char: "Ů", code: "016E", name: "U mit Ring groß / Tschechisch (latin capital letter u with ring above)", category: "tschechisch" },

  // Pfeile, Einheiten & Brüche
  { char: "→", code: "2192", name: "Pfeil rechts (rightwards arrow)", category: "symbole" },
  { char: "←", code: "2190", name: "Pfeil links (leftwards arrow)", category: "symbole" },
  { char: "↔", code: "2194", name: "Doppelpfeil (left right arrow)", category: "symbole" },
  { char: "×", code: "00D7", name: "Malzeichen (multiplication sign)", category: "symbole" },
  { char: "÷", code: "00F7", name: "Geteiltzeichen (division sign)", category: "symbole" },
  { char: "±", code: "00B1", name: "Plusminus (plus-minus sign)", category: "symbole" },
  { char: "‰", code: "2030", name: "Promille (per mille sign)", category: "symbole" },
  { char: "°", code: "00B0", name: "Gradzeichen (degree sign)", category: "symbole" },
  { char: "½", code: "00BD", name: "Einhalb (vulgar fraction one half)", category: "symbole" },
  { char: "¼", code: "00BC", name: "Einviertel (vulgar fraction one quarter)", category: "symbole" },
  { char: "¾", code: "00BE", name: "Dreiviertel (vulgar fraction three quarters)", category: "symbole" },
  { char: "©", code: "00A9", name: "Copyright (copyright sign)", category: "symbole" },
  { char: "®", code: "00AE", name: "Registriert (registered sign)", category: "symbole" },
  { char: "™", code: "2122", name: "Trademark (trade mark sign)", category: "symbole" },
];

const CATEGORIES = [
  { id: "alle", label: "Alle" },
  { id: "leerzeichen", label: "Leerzeichen" },
  { id: "typografie", label: "Typografie" },
  { id: "historisch", label: "Historisch" },
  { id: "symbole", label: "Pfeile & Brüche" },
  { id: "nordisch", label: "Nordisch" },
  { id: "franzoesisch", label: "Französisch" },
  { id: "tschechisch", label: "Tschechisch" },
  { id: "custom", label: "Eigene" },
];

const MAX_RECENT = 10;

function normalizeCustomGlyphs(raw) {
  if (!Array.isArray(raw)) return [];
  return raw
    .filter((item) => item && typeof item.char === "string" && item.char.length > 0)
    .map((item) => ({
      char: item.char,
      label: typeof item.label === "string" ? item.label : item.char,
      code:
        typeof item.code === "string"
          ? item.code
          : item.char.codePointAt(0).toString(16).toUpperCase().padStart(4, "0"),
      name: typeof item.name === "string" ? item.name : item.char,
      category: "custom",
    }));
}

function inCategory(glyph, catId) {
  if (catId === "alle") return true;
  if (glyph.category === catId) return true;
  return Array.isArray(glyph.alsoCategories) && glyph.alsoCategories.includes(catId);
}

function matchesQuery(glyph, query) {
  if (!query) return true;
  const q = query.trim().toLowerCase().replace(/^u\+/, "");
  if (!q) return true;
  const code = String(glyph.code || "").toLowerCase().replace(/^u\+/, "");
  return (
    glyph.char.toLowerCase().includes(q) ||
    code.includes(q) ||
    String(glyph.name || "").toLowerCase().includes(q)
  );
}

export async function register(ctx) {
  let config = {};
  try {
    config = (await ctx.config.read()) || {};
  } catch {
    config = {};
  }

  let recentChars = Array.isArray(config.recent)
    ? config.recent.filter((s) => typeof s === "string" && s.length > 0).slice(0, MAX_RECENT)
    : [];
  let customGlyphs = normalizeCustomGlyphs(config.custom);
  let activeCategory = "alle";
  let searchInput = null;
  let contentHost = null;
  let tabsHost = null;

  function allGlyphs() {
    return [...customGlyphs, ...BASE_GLYPHS];
  }

  function findGlyphByChar(ch) {
    return allGlyphs().find((g) => g.char === ch) || {
      char: ch,
      label: ch,
      code: ch.codePointAt(0)?.toString(16).toUpperCase().padStart(4, "0") || "",
      name: ch,
      category: "custom",
    };
  }

  async function saveRecent(ch) {
    recentChars = [ch, ...recentChars.filter((c) => c !== ch)].slice(0, MAX_RECENT);
    const nextCfg = { ...config, recent: recentChars };
    if (Array.isArray(config.custom)) {
      nextCfg.custom = config.custom;
    }
    config = nextCfg;
    try {
      await ctx.config.write(nextCfg);
    } catch {
      // Speichern ist optional
    }
  }

  function makeGlyphButton(glyph) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "glyphen-btn";
    btn.title = `${glyph.name} (${glyph.code})`;

    const ch = document.createElement("span");
    ch.className = "glyphen-char";
    ch.textContent = glyph.label || glyph.char;

    const code = document.createElement("span");
    code.className = "glyphen-code";
    code.textContent = String(glyph.code || "").replace(/^U\+/, "");

    btn.append(ch, code);
    btn.addEventListener("click", () => {
      ctx.editor.insert(glyph.char);
      saveRecent(glyph.char).then(() => render());
    });
    return btn;
  }

  function renderTabs() {
    if (!tabsHost) return;
    tabsHost.innerHTML = "";
    for (const cat of CATEGORIES) {
      if (cat.id === "custom" && customGlyphs.length === 0) continue;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `glyphen-tab${activeCategory === cat.id ? " is-active" : ""}`;
      btn.textContent = cat.label;
      btn.addEventListener("click", () => {
        activeCategory = cat.id;
        renderTabs();
        render();
      });
      tabsHost.append(btn);
    }
  }

  function render() {
    if (!contentHost) return;
    contentHost.innerHTML = "";
    const query = searchInput ? searchInput.value : "";

    if (!query && activeCategory === "alle" && recentChars.length > 0) {
      const lbl = document.createElement("div");
      lbl.className = "glyphen-section-label";
      lbl.textContent = "Zuletzt verwendet";
      const grid = document.createElement("div");
      grid.className = "glyphen-grid";
      for (const ch of recentChars) {
        grid.append(makeGlyphButton(findGlyphByChar(ch)));
      }
      contentHost.append(lbl, grid);
    }

    const filtered = allGlyphs().filter((g) => {
      if (!inCategory(g, activeCategory)) return false;
      return matchesQuery(g, query);
    });

    const lbl = document.createElement("div");
    lbl.className = "glyphen-section-label";
    lbl.textContent = query
      ? `Treffer (${filtered.length})`
      : CATEGORIES.find((c) => c.id === activeCategory)?.label || "Glyphen";
    contentHost.append(lbl);

    if (filtered.length === 0) {
      const empty = document.createElement("p");
      empty.className = "field-hint";
      empty.textContent = "Keine passende Glyphe gefunden.";
      contentHost.append(empty);
      return;
    }

    const grid = document.createElement("div");
    grid.className = "glyphen-grid";
    for (const g of filtered) {
      grid.append(makeGlyphButton(g));
    }
    contentHost.append(grid);
  }

  ctx.ui.addDrawer({
    id: "picker",
    side: "right",
    label: "Glyphen",
    title: "Glyphen-Picker",
    mount(container) {
      const root = document.createElement("div");
      root.className = "glyphen-panel";

      searchInput = document.createElement("input");
      searchInput.type = "text";
      searchInput.className = "field-control";
      searchInput.placeholder = "Suchen (Name oder Hex, z. B. 2183)…";
      searchInput.autocomplete = "off";
      searchInput.addEventListener("input", render);

      tabsHost = document.createElement("div");
      tabsHost.className = "glyphen-tabs";

      contentHost = document.createElement("div");
      contentHost.style.display = "flex";
      contentHost.style.flexDirection = "column";
      contentHost.style.gap = "8px";

      const hint = document.createElement("p");
      hint.className = "field-hint";
      hint.style.marginTop = "auto";
      hint.textContent = "Eigene Glyphen: plugin_configs/glyphen.toml ([[custom]]).";

      root.append(searchInput, tabsHost, contentHost, hint);
      container.append(root);
      renderTabs();
      render();
    },
  });

  ctx.commands.register({
    id: "glyphen.open",
    title: "Glyphen-Picker öffnen",
    shortcut: "Mod-g",
    run() {
      ctx.ui.toggleDrawer("picker");
      setTimeout(() => {
        searchInput?.focus();
        searchInput?.select();
      }, 40);
    },
  });
}
