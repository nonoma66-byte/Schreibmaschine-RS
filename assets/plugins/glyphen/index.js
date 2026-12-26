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
  { char: "»", code: "00BB", name: "Guillemet rechts (right double angle quote)", category: "typografie" },
  { char: "«", code: "00AB", name: "Guillemet links (left double angle quote)", category: "typografie" },
  { char: "–", code: "2013", name: "Gedankenstrich / Halbgeviertstrich (en dash)", category: "typografie" },
  { char: "—", code: "2014", name: "Geviertstrich (em dash)", category: "typografie" },
  { char: "…", code: "2026", name: "Auslassungspunkte (horizontal ellipsis)", category: "typografie" },
  { char: "§", code: "00A7", name: "Paragrafenzeichen (section sign)", category: "typografie" },
  { char: "†", code: "2020", name: "Kreuz / Obelus (dagger)", category: "typografie" },
  { char: "‡", code: "2021", name: "Doppelkreuz (double dagger)", category: "typografie" },
  { char: "¶", code: "00B6", name: "Alinea / Absatzzeichen (pilcrow)", category: "typografie" },
  { char: "•", code: "2022", name: "Aufzählungspunkt (bullet)", category: "typografie" },
  { char: "·", code: "00B7", name: "Mittelpunkt (middle dot)", category: "typografie" },

  // Historisch & Buchsatz
  { char: "Ↄ", code: "2183", name: "Umgedrehtes römisches C / Claudianisches Antisigma (roman numeral reversed one hundred)", category: "historisch" },
  { char: "ↀ", code: "2180", name: "Römisches Apostrophus 1000 (roman numeral one thousand c d)", category: "historisch" },
  { char: "ↁ", code: "2181", name: "Römisches Zeichen 5000 (roman numeral five thousand)", category: "historisch" },
  { char: "ↂ", code: "2182", name: "Römisches Zeichen 10000 (roman numeral ten thousand)", category: "historisch" },
  { char: "ſ", code: "017F", name: "Langes s (latin small letter long s)", category: "historisch" },
  { char: "☞", code: "261E", name: "Zeigehand / Manicula (white right pointing index)", category: "historisch" },
  { char: "❦", code: "2766", name: "Blatt / Fleuron / Aldusblatt (floral heart)", category: "historisch" },
  { char: "æ", code: "00E6", name: "Ligatur ae klein (latin small letter ae)", category: "historisch" },
  { char: "œ", code: "0153", name: "Ligatur oe klein (latin small ligature oe)", category: "historisch" },
  { char: "Æ", code: "00C6", name: "Ligatur AE groß (latin capital letter ae)", category: "historisch" },
  { char: "Œ", code: "0152", name: "Ligatur OE groß (latin capital ligature oe)", category: "historisch" },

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
      if (activeCategory !== "alle" && g.category !== activeCategory) return false;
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
