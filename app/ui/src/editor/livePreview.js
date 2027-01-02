import { Decoration, ViewPlugin, WidgetType } from "@codemirror/view";

const hideMark = Decoration.replace({});
const syntaxMark = Decoration.mark({ class: "cm-tp-syntax" });

const headingLineMarks = {
  1: Decoration.line({ class: "cm-tp-h1" }),
  2: Decoration.line({ class: "cm-tp-h2" }),
  3: Decoration.line({ class: "cm-tp-h3" }),
  4: Decoration.line({ class: "cm-tp-h4" }),
};

const boldMark = Decoration.mark({ class: "cm-tp-bold" });
const italicMark = Decoration.mark({ class: "cm-tp-italic" });
const underlineMark = Decoration.mark({ class: "cm-tp-underline" });
const strikeMark = Decoration.mark({ class: "cm-tp-strike" });
const smallcapsMark = Decoration.mark({ class: "cm-tp-smallcaps" });
const gesperrtMark = Decoration.mark({ class: "cm-tp-gesperrt" });
const zutatMark = Decoration.mark({ class: "cm-live-zutat" });
const rubrumMark = Decoration.mark({ class: "cm-tp-rubrum" });
const rubrMark = Decoration.mark({ class: "cm-tp-rubr" });
const antiquaMark = Decoration.mark({ class: "cm-tp-antiqua" });

class InlineChipWidget extends WidgetType {
  constructor(label, cls, title = "") {
    super();
    this.label = label;
    this.cls = cls;
    this.title = title;
  }

  eq(other) {
    return other instanceof InlineChipWidget && other.label === this.label && other.cls === this.cls;
  }

  toDOM() {
    const span = document.createElement("span");
    span.className = this.cls;
    span.textContent = this.label;
    if (this.title) span.title = this.title;
    return span;
  }

  ignoreEvent() {
    return false;
  }
}

const SIZE_WRAPPERS = [
  ["tiny", Decoration.mark({ class: "cm-tp-size-tiny" })],
  ["scriptsize", Decoration.mark({ class: "cm-tp-size-scriptsize" })],
  ["footnotesize", Decoration.mark({ class: "cm-tp-size-footnotesize" })],
  ["small", Decoration.mark({ class: "cm-tp-size-small" })],
  ["large", Decoration.mark({ class: "cm-tp-size-large" })],
  ["Large", Decoration.mark({ class: "cm-tp-size-Large" })],
  ["LARGE", Decoration.mark({ class: "cm-tp-size-LARGE" })],
  ["huge", Decoration.mark({ class: "cm-tp-size-huge" })],
  ["Huge", Decoration.mark({ class: "cm-tp-size-Huge" })],
];

class DocHeaderWidget extends WidgetType {
  constructor(label, lineFrom) {
    super();
    this.label = label;
    this.lineFrom = lineFrom;
  }

  eq(other) {
    return other instanceof DocHeaderWidget && other.label === this.label;
  }

  toDOM(view) {
    const pill = document.createElement("button");
    pill.type = "button";
    pill.className = "cm-sm-header-pill";
    pill.textContent = this.label;
    pill.title = "Kopf-Layout / Briefkopf bearbeiten (Alt+Klick für Rohtext)";
    pill.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.altKey) {
        view.dispatch({ selection: { anchor: this.lineFrom } });
        view.focus();
      } else {
        view.dom.dispatchEvent(new CustomEvent("sm-open-doc-header", { bubbles: true }));
      }
    });
    return pill;
  }

  ignoreEvent() {
    return true;
  }
}

class BlankLineWidget extends WidgetType {
  constructor(label, lineFrom, lineTo) {
    super();
    this.label = label;
    this.lineFrom = lineFrom;
    this.lineTo = lineTo;
  }

  eq(other) {
    return (
      other.label === this.label &&
      other.lineFrom === this.lineFrom &&
      other.lineTo === this.lineTo
    );
  }

  toDOM(view) {
    const wrap = document.createElement("span");
    wrap.className = "cm-tp-blank-line";
    const text = document.createElement("span");
    text.textContent = this.label;
    const removeBtn = document.createElement("button");
    removeBtn.type = "button";
    removeBtn.className = "cm-tp-blank-remove";
    removeBtn.textContent = "×";
    removeBtn.title = "Abstand entfernen";
    removeBtn.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
    });
    removeBtn.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      const docLen = view.state.doc.length;
      const to = this.lineTo < docLen ? this.lineTo + 1 : this.lineTo;
      const from = this.lineTo < docLen ? this.lineFrom : Math.max(0, this.lineFrom - 1);
      view.dispatch({ changes: { from, to, insert: "" } });
      view.focus();
    });
    wrap.append(text, removeBtn);
    return wrap;
  }

  ignoreEvent() {
    return true;
  }
}

class SceneBreakWidget extends WidgetType {
  constructor(lineFrom) {
    super();
    this.lineFrom = lineFrom;
  }

  eq(other) {
    return other instanceof SceneBreakWidget && other.lineFrom === this.lineFrom;
  }

  toDOM(view) {
    const wrap = document.createElement("div");
    wrap.className = "cm-live-szene";
    wrap.title = "Szenentrenner (#szene) — klicken zum Bearbeiten";
    const ruleL = document.createElement("span");
    ruleL.className = "cm-live-szene-rule";
    const glyph = document.createElement("span");
    glyph.className = "cm-live-szene-glyph";
    glyph.textContent = "✦";
    const ruleR = document.createElement("span");
    ruleR.className = "cm-live-szene-rule";
    wrap.append(ruleL, glyph, ruleR);
    wrap.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
      view.dispatch({ selection: { anchor: this.lineFrom } });
      view.focus();
    });
    return wrap;
  }

  ignoreEvent() {
    return true;
  }
}

class VignetteWidget extends WidgetType {
  constructor(name, start) {
    super();
    this.name = name;
    this.start = start;
  }

  eq(other) {
    return (
      other instanceof VignetteWidget &&
      other.name === this.name &&
      other.start === this.start
    );
  }

  toDOM(view) {
    const chip = document.createElement("span");
    chip.className = "cm-live-vignette";
    chip.textContent = `◆ ${this.name}`;
    chip.title = `#vignette("${this.name}") — klicken zum Bearbeiten`;
    chip.addEventListener("mousedown", (e) => {
      e.preventDefault();
      e.stopPropagation();
      view.dispatch({ selection: { anchor: this.start } });
      view.focus();
    });
    return chip;
  }

  ignoreEvent() {
    return true;
  }
}

function selectionTouchesRange(selection, from, to) {
  for (const range of selection.ranges) {
    if (range.to >= from && range.from <= to) {
      return true;
    }
  }
  return false;
}

function addInlineMatches(text, lineFrom, selection, regex, openLen, closeLen, styleDeco, decos, blocked) {
  regex.lastIndex = 0;
  let match;
  while ((match = regex.exec(text)) !== null) {
    const start = lineFrom + match.index;
    const end = start + match[0].length;

    if (blocked.some((b) => start < b.to && end > b.from)) {
      continue;
    }

    const contentStart = start + openLen;
    const contentEnd = end - closeLen;
    if (contentEnd <= contentStart) continue;

    const active = selectionTouchesRange(selection, start, end);
    const markerDeco = active ? syntaxMark : hideMark;

    decos.push({ from: start, to: contentStart, deco: markerDeco });
    decos.push({ from: contentStart, to: contentEnd, deco: styleDeco });
    decos.push({ from: contentEnd, to: end, deco: markerDeco });
    blocked.push({ from: start, to: end });
  }
}

function buildDecorations(view) {
  const { doc, selection } = view.state;
  const lineDecos = [];
  const markDecos = [];

  for (const { from, to } of view.visibleRanges) {
    let pos = from;
    while (pos <= to) {
      const line = doc.lineAt(pos);
      const text = line.text;
      const lineActive = selectionTouchesRange(selection, line.from, line.to);
      const blocked = [];

      // Spec 010 / 018: Optionaler Kopf-Kommentar in Zeile 1 (`// @sm ...`) als kompakte Info-Zeile einklappen
      if (line.number === 1 && /^\s*\/\/\s*@sm(\s+|$)/.test(text)) {
        if (!lineActive) {
          const presetMatch = text.match(/preset="([^"]+)"/);
          const presetLabel = presetMatch ? presetMatch[1] : "Standard";
          const isLetter = /brief_din5008|\bbrief_|letter_/.test(text);
          const label = isLetter
            ? `Brief: ${presetLabel} · Briefkopf bearbeiten`
            : `Layout: ${presetLabel} · angepasst`;
          markDecos.push({
            from: line.from,
            to: line.to,
            deco: Decoration.replace({
              widget: new DocHeaderWidget(label, line.from),
            }),
          });
        } else {
          markDecos.push({ from: line.from, to: line.to, deco: syntaxMark });
        }
        if (line.to >= to) break;
        pos = line.to + 1;
        continue;
      }

      // Setzkasten: Szenentrenner (#szene) ruhig darstellen (Spec 023)
      if (/^\s*#szene\s*$/.test(text)) {
        if (!lineActive) {
          markDecos.push({
            from: line.from,
            to: line.to,
            deco: Decoration.replace({
              widget: new SceneBreakWidget(line.from),
            }),
          });
        } else {
          markDecos.push({ from: line.from, to: line.to, deco: syntaxMark });
        }
        if (line.to >= to) break;
        pos = line.to + 1;
        continue;
      }

      // Halbe & ganze Leerzeile: #v(0.5em) / #v(1em)
      const blankMatch = text.match(/^\s*#v\(\s*(0\.5|1(?:\.0)?)em\s*\)\s*$/);
      if (blankMatch) {
        if (!lineActive) {
          const isHalf = blankMatch[1] === "0.5";
          markDecos.push({
            from: line.from,
            to: line.to,
            deco: Decoration.replace({
              widget: new BlankLineWidget(isHalf ? "½ Zeile" : "1 Zeile", line.from, line.to),
            }),
          });
        } else {
          markDecos.push({ from: line.from, to: line.to, deco: syntaxMark });
        }
        if (line.to >= to) break;
        pos = line.to + 1;
        continue;
      }

      // Überschriften (= , == , === , ==== )
      const headingMatch = text.match(/^(={1,4})(\s+)/);
      if (headingMatch) {
        const level = headingMatch[1].length;
        const markerEnd = line.from + headingMatch[0].length;
        lineDecos.push(headingLineMarks[level].range(line.from));
        markDecos.push({
          from: line.from,
          to: markerEnd,
          deco: lineActive ? syntaxMark : hideMark,
        });
      }

      // Typografische Inline-Wrapper
      addInlineMatches(
        text,
        line.from,
        selection,
        /#underline\[([^\[\]\n]+)\]/g,
        "#underline[".length,
        1,
        underlineMark,
        markDecos,
        blocked,
      );
      addInlineMatches(
        text,
        line.from,
        selection,
        /#strike\[([^\[\]\n]+)\]/g,
        "#strike[".length,
        1,
        strikeMark,
        markDecos,
        blocked,
      );
      addInlineMatches(
        text,
        line.from,
        selection,
        /#smallcaps\[([^\[\]\n]+)\]/g,
        "#smallcaps[".length,
        1,
        smallcapsMark,
        markDecos,
        blocked,
      );
      addInlineMatches(
        text,
        line.from,
        selection,
        /#gesperrt\[([^\[\]\n]+)\]/g,
        "#gesperrt[".length,
        1,
        gesperrtMark,
        markDecos,
        blocked,
      );

      // Spec 024: Historischer Satz & Marginalien Live-Preview
      addInlineMatches(text, line.from, selection, /#rubrum\[([^\[\]\n]+)\]/g, "#rubrum[".length, 1, rubrumMark, markDecos, blocked);
      addInlineMatches(text, line.from, selection, /#rubr\[([^\[\]\n]+)\]/g, "#rubr[".length, 1, rubrMark, markDecos, blocked);
      addInlineMatches(text, line.from, selection, /#antiqua\[([^\[\]\n]+)\]/g, "#antiqua[".length, 1, antiquaMark, markDecos, blocked);

      for (const [re, mk] of [
        [/#alinea\b/g, () => new InlineChipWidget("¶", "cm-tp-alinea", "Alinea (#alinea)")],
        [/#manicula\b/g, () => new InlineChipWidget("☞", "cm-tp-manicula", "Manicula (#manicula)")],
        [/#zeit\(\s*"([^"\n]+)"(?:\s*,\s*"([^"\n]*)")?\s*\)/g, (m) => new InlineChipWidget(m[2] ? `${m[1]} · ${m[2]}` : m[1], "cm-tp-margin-chip cm-tp-zeit-chip", "Zeitstrahl-Marker (#zeit)")],
        [/#rand\[([^\[\]\n]+)\]/g, (m) => new InlineChipWidget(m[1], "cm-tp-margin-chip", "Randglosse (#rand)")],
        [/#glossar\(\s*"([^"\n]+)"(?:[^)\n]*)\)/g, (m) => new InlineChipWidget(`Glossar: ${m[1]}`, "cm-tp-margin-chip", "Randglossar (#glossar)")],
        [/#stelle\(\s*"([^"\n]+)"\s*\)/g, (m) => new InlineChipWidget(m[1], "cm-tp-margin-chip", "Parallelstelle (#stelle)")],
        [/#art\(\s*"([^"\n]+)"(?:\s*,\s*autor:\s*"([^"\n]*)")?\s*\)/g, (m) => new InlineChipWidget(m[2] ? `${m[1]} ${m[2]}` : m[1], "cm-tp-italic", "Biologischer Artname (#art)")],
        [/#b\b/g, () => new InlineChipWidget("♭", "cm-tp-music", "Be (#b)")],
        [/#kreuz\b/g, () => new InlineChipWidget("♯", "cm-tp-music", "Kreuz (#kreuz)")],
        [/#aufloesung\b/g, () => new InlineChipWidget("♮", "cm-tp-music", "Auflösungszeichen (#aufloesung)")],
      ]) {
        let hm;
        while ((hm = re.exec(text)) !== null) {
          const start = line.from + hm.index;
          const end = start + hm[0].length;
          if (blocked.some((b) => start < b.to && end > b.from)) continue;
          const active = selectionTouchesRange(selection, start, end);
          if (!active) {
            markDecos.push({ from: start, to: end, deco: Decoration.replace({ widget: mk(hm) }) });
          } else {
            markDecos.push({ from: start, to: end, deco: syntaxMark });
          }
          blocked.push({ from: start, to: end });
        }
      }

      // Spec 027: Inline-Zutatenmarker #zutat[...] / #zutat(...)[...] ruhig darstellen
      const zutatRe = /#zutat(?:\([^)\n]*\))?\[([^\[\]\n]+)\]/g;
      let zm;
      while ((zm = zutatRe.exec(text)) !== null) {
        const start = line.from + zm.index;
        const end = start + zm[0].length;
        if (blocked.some((b) => start < b.to && end > b.from)) continue;
        const openLen = zm[0].indexOf("[") + 1;
        const contentStart = start + openLen;
        const contentEnd = end - 1;
        if (contentEnd <= contentStart) continue;
        const active = selectionTouchesRange(selection, start, end);
        const markerDeco = active ? syntaxMark : hideMark;
        markDecos.push({ from: start, to: contentStart, deco: markerDeco });
        markDecos.push({ from: contentStart, to: contentEnd, deco: zutatMark });
        markDecos.push({ from: contentEnd, to: end, deco: markerDeco });
        blocked.push({ from: start, to: end });
      }

      // Spec 023: Inline-Vignette #vignette("name") ruhig darstellen
      const vignetteRe = /#vignette\(\s*"([^"\n]+)"\s*\)/g;
      let vm;
      while ((vm = vignetteRe.exec(text)) !== null) {
        const start = line.from + vm.index;
        const end = start + vm[0].length;
        if (blocked.some((b) => start < b.to && end > b.from)) continue;
        const active = selectionTouchesRange(selection, start, end);
        if (!active) {
          markDecos.push({
            from: start,
            to: end,
            deco: Decoration.replace({
              widget: new VignetteWidget(vm[1], start),
            }),
          });
        } else {
          markDecos.push({ from: start, to: end, deco: syntaxMark });
        }
        blocked.push({ from: start, to: end });
      }

      // Relative Schriftgrößen (#tiny[...] .. #Huge[...])
      for (const [name, deco] of SIZE_WRAPPERS) {
        addInlineMatches(
          text,
          line.from,
          selection,
          new RegExp(`#${name}\\[([^\\[\\]\\n]+)\\]`, "g"),
          name.length + 2,
          1,
          deco,
          markDecos,
          blocked,
        );
      }

      // Fett: *Text*
      addInlineMatches(
        text,
        line.from,
        selection,
        /(?<!\*)\*([^\s*](?:[^*\n]*[^\s*])?)\*(?!\*)/g,
        1,
        1,
        boldMark,
        markDecos,
        blocked,
      );

      // Kursiv: _Text_
      addInlineMatches(
        text,
        line.from,
        selection,
        /(?<![A-Za-z0-9_])_([^\s_](?:[^_\n]*[^\s_])?)_(?![A-Za-z0-9_])/g,
        1,
        1,
        italicMark,
        markDecos,
        blocked,
      );

      if (line.to >= to) break;
      pos = line.to + 1;
    }
  }

  markDecos.sort((a, b) => a.from - b.from || a.to - b.to);

  const ranges = [...lineDecos];
  for (const item of markDecos) {
    if (item.to > item.from) {
      ranges.push(item.deco.range(item.from, item.to));
    }
  }

  return Decoration.set(ranges, true);
}

/**
 * CodeMirror-6-Plugin für dezente Prosa-Typst-Live-Preview.
 * Blendet Typst-Syntaxzeichen aus, sobald der Cursor die Zeile bzw. Markierung verlässt.
 */
export const livePreviewPlugin = ViewPlugin.fromClass(
  class {
    constructor(view) {
      this.decorations = buildDecorations(view);
    }

    update(update) {
      if (update.docChanged || update.viewportChanged || update.selectionSet) {
        this.decorations = buildDecorations(update.view);
      }
    }
  },
  {
    decorations: (plugin) => plugin.decorations,
  },
);
