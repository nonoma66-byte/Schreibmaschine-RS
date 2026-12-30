import { insertCorrectionMark } from "../editor/lektoratMarks.js";

function matchCase(source, target) {
  if (!source || !target) return target;
  if (source === source.toUpperCase() && source.length > 1) {
    return target.toUpperCase();
  }
  const first = source[0];
  if (first && first === first.toUpperCase() && first !== first.toLowerCase()) {
    return target[0].toUpperCase() + target.slice(1);
  }
  return target;
}

function getWordRangeAt(state, pos) {
  const safe = Math.max(0, Math.min(state.doc.length, pos));
  const line = state.doc.lineAt(safe);
  const text = line.text;
  const rel = safe - line.from;
  const isWord = (ch) => /[\p{L}\-']/u.test(ch);
  let lo = rel;
  let hi = rel;
  while (lo > 0 && isWord(text[lo - 1])) lo -= 1;
  while (hi < text.length && isWord(text[hi])) hi += 1;
  const word = text.slice(lo, hi).replace(/^[-']+|[-']+$/g, "");
  if (!word) return null;
  const startOff = text.slice(lo, hi).indexOf(word);
  return {
    word,
    from: line.from + lo + startOff,
    to: line.from + lo + startOff + word.length,
  };
}

/**
 * Kontextmenü (Rechtsklick) für das Lektorat:
 * - Rechtschreibvorschläge + Wörterbuch hinzufügen
 * - OpenThesaurus-Synonyme (offline)
 * - Prosa-Typst-Korrekturmarkierungen (#ins, #del, #sub, #mark, #notiz)
 * - Nachschlagen im Standardbrowser (Duden, DWDS, Wiktionary, Wikipedia + settings.toml)
 */
export function setupEditorContextMenu({
  getEditorView,
  getSpellErrors,
  getLookupSources,
  suggestWordFn,
  lookupSynonymsFn,
  addVocabWordFn,
  openLookupUrlFn,
  openLektoratTabFn,
  onInsertRegister,
  onInsertFootnote,
  onInsertAnker,
  onInsertInfobox,
  onImportSelectionToSources,
  onOpenSources,
  onCreateTaxoDraftFromSelection,
  onSendSelectionToAiWorkshop,
  notify,
}) {
  let menuEl = null;

  function close() {
    if (menuEl) {
      menuEl.remove();
      menuEl = null;
    }
  }

  function addSectionLabel(parent, label) {
    const el = document.createElement("div");
    el.className = "sm-ctx-label";
    el.textContent = label;
    parent.append(el);
  }

  function addItem(parent, label, onClick, { muted = false, hint = "" } = {}) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `sm-ctx-item${muted ? " is-muted" : ""}`;
    const text = document.createElement("span");
    text.textContent = label;
    btn.append(text);
    if (hint) {
      const h = document.createElement("span");
      h.className = "sm-ctx-hint";
      h.textContent = hint;
      btn.append(h);
    }
    btn.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
    });
    btn.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      close();
      onClick();
    });
    parent.append(btn);
    return btn;
  }

  function addSep(parent) {
    const sep = document.createElement("div");
    sep.className = "sm-ctx-sep";
    parent.append(sep);
  }

  function replaceRange(view, from, to, rawReplacement, origWord) {
    const replacement = matchCase(origWord, rawReplacement);
    view.dispatch({
      changes: { from, to, insert: replacement },
      selection: { anchor: from + replacement.length },
    });
    view.focus();
  }

  const host = document.getElementById("editor-host");
  if (!host) return { close };

  host.addEventListener("contextmenu", async (event) => {
    const view = getEditorView?.();
    if (!view) return;
    if (event.target.closest("input, textarea, select, button")) return;

    event.preventDefault();
    close();

    const main = view.state.selection.main;
    let target = null;
    if (!main.empty) {
      const selText = view.state.sliceDoc(main.from, main.to).trim();
      if (selText && !selText.includes("\n") && selText.length <= 80) {
        target = { word: selText, from: main.from, to: main.to };
      }
    }
    if (!target) {
      const pos = view.posAtCoords({ x: event.clientX, y: event.clientY });
      if (pos !== null) {
        target = getWordRangeAt(view.state, pos);
      }
    }

    const menu = document.createElement("div");
    menu.className = "sm-ctx-menu";
    menu.setAttribute("role", "menu");
    menuEl = menu;

    // 1. Rechtschreibung (falls Treffer auf Wort)
    if (target) {
      const spellList = getSpellErrors?.() || [];
      const spellHit = spellList.find(
        (s) => target.from >= (s.from_utf16 ?? s.from) && target.to <= (s.to_utf16 ?? s.to),
      );
      if (spellHit) {
        addSectionLabel(menu, `Rechtschreibung: ${target.word}`);
        let suggestions = Array.isArray(spellHit.suggestions) ? spellHit.suggestions : [];
        if (suggestions.length === 0 && suggestWordFn) {
          try {
            suggestions = await suggestWordFn(target.word);
          } catch {
            suggestions = [];
          }
        }
        if (suggestions.length > 0) {
          for (const s of suggestions.slice(0, 5)) {
            addItem(menu, s, () => replaceRange(view, spellHit.from_utf16, spellHit.to_utf16, s, target.word));
          }
        } else {
          addItem(menu, "Keine Vorschläge gefunden", () => {}, { muted: true });
        }
        addItem(menu, "+ Projektwörterbuch", () => addVocabWordFn?.("project", target.word));
        addItem(menu, "+ Persönliches Wörterbuch", () => addVocabWordFn?.("personal", target.word));
        addSep(menu);
      }
    }

    // 2. Synonyme (OpenThesaurus offline)
    if (target && lookupSynonymsFn) {
      addSectionLabel(menu, "Synonyme");
      const synHolder = document.createElement("div");
      synHolder.className = "sm-ctx-syn-wrap";
      const loading = document.createElement("div");
      loading.className = "sm-ctx-item is-muted";
      loading.textContent = "Suche…";
      synHolder.append(loading);
      menu.append(synHolder);

      lookupSynonymsFn(target.word)
        .then((res) => {
          if (menuEl !== menu) return;
          synHolder.innerHTML = "";
          if (!res?.thesaurus_found) {
            const btn = addItem(synHolder, "OpenThesaurus laden…", () => openLektoratTabFn?.("style"), {
              muted: true,
            });
            btn.title = "Über Ressourcen-Manager nachladen";
            return;
          }
          const flat = [];
          for (const g of res.groups || []) {
            for (const entry of g.entries || []) {
              if (!flat.some((x) => x.term === entry.term)) flat.push(entry);
              if (flat.length >= 6) break;
            }
            if (flat.length >= 6) break;
          }
          if (flat.length === 0) {
            addItem(synHolder, "Keine Synonyme gefunden", () => {}, { muted: true });
            return;
          }
          for (const entry of flat) {
            addItem(synHolder, entry.display || entry.term, () =>
              replaceRange(view, target.from, target.to, entry.term, target.word),
            );
          }
        })
        .catch(() => {
          if (menuEl === menu) {
            synHolder.innerHTML = "";
            addItem(synHolder, "Offline nicht verfügbar", () => {}, { muted: true });
          }
        });
      addSep(menu);
    }

    // 3. Korrektur-Markierungen
    addSectionLabel(menu, "Korrektur");
    addItem(menu, "Einfügen", () => insertCorrectionMark(view, "ins"), { hint: "#ins" });
    addItem(menu, "Streichen", () => insertCorrectionMark(view, "del"), { hint: "#del" });
    addItem(menu, "Ersetzen", () => insertCorrectionMark(view, "sub"), { hint: "#sub" });
    addItem(menu, "Markieren", () => insertCorrectionMark(view, "mark"), { hint: "#mark" });
    addItem(menu, "Notiz / Blase", () => insertCorrectionMark(view, "notiz"), { hint: "#notiz" });

    // 3b. Buch & Satz (Spec 013–015)
    if (
      onInsertRegister ||
      onInsertFootnote ||
      onInsertAnker ||
      onInsertInfobox ||
      onOpenSources ||
      (onImportSelectionToSources && !main.empty)
    ) {
      addSep(menu);
      addSectionLabel(menu, "Buch & Satz");
      if (onInsertFootnote) {
        addItem(menu, "Fußnote einfügen", () => onInsertFootnote(), { hint: "#footnote" });
      }
      if (onInsertRegister) {
        addItem(menu, "Als Registereintrag…", () => onInsertRegister(), { hint: "#reg" });
      }
      if (onInsertAnker) {
        addItem(menu, "Taxo-Anker einfügen", () => onInsertAnker(), { hint: "#anker" });
      }
      if (onInsertInfobox) {
        addItem(menu, "Infobox einfügen", () => onInsertInfobox(), { hint: "#infobox" });
      }
      if (onImportSelectionToSources && !main.empty) {
        addItem(menu, "In Quellen-Werkstatt einlesen", () => onImportSelectionToSources(), { hint: "BibTeX" });
      }
      if (onCreateTaxoDraftFromSelection && !main.empty) {
        addItem(menu, "Taxo-Zettelentwurf aus Auswahl (KI)…", () => onCreateTaxoDraftFromSelection(), { hint: "T2/T3" });
      }
      if (onSendSelectionToAiWorkshop && !main.empty) {
        addItem(menu, "In KI-Werkstatt prüfen…", () => onSendSelectionToAiWorkshop(), { hint: "text_core" });
      }
      if (onOpenSources) {
        addItem(menu, "Quellen-Werkstatt öffnen", () => onOpenSources(), { hint: "literatur.bib" });
      }
    }

    // 4. Nachschlagen im Browser
    const sources = getLookupSources?.() || [];
    if (target && sources.length > 0) {
      addSep(menu);
      addSectionLabel(menu, `Nachschlagen: ${target.word}`);
      for (const src of sources) {
        addItem(menu, src.name, () => {
          Promise.resolve(openLookupUrlFn?.(src.url, target.word)).catch((err) =>
            notify?.(`Nachschlagen fehlgeschlagen: ${err}`, true),
          );
        }, { hint: "↗" });
      }
    }

    document.body.append(menu);
    const mw = 240;
    const mh = Math.min(440, menu.scrollHeight || 280);
    const left = Math.max(8, Math.min(window.innerWidth - mw - 8, event.clientX));
    const top = Math.max(8, Math.min(window.innerHeight - mh - 8, event.clientY));
    menu.style.left = `${left}px`;
    menu.style.top = `${top}px`;
  });

  document.addEventListener("mousedown", (e) => {
    if (menuEl && !menuEl.contains(e.target)) close();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") close();
  });

  return { close };
}
