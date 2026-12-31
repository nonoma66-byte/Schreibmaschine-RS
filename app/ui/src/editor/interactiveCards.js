import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType } from "@codemirror/view";

import {
  attachOrEditCardNotiz,
  createCardNotizBadge,
  findAttachedNotizBefore,
  openNotizPopover,
} from "./lektoratMarks.js";
import {
  bildToUmfluss,
  hasTableStyleOverrides,
  scanProsaBlocks,
  serializeBild,
  serializeBildreihe,
  serializeCsvTabelle,
  serializeRezept,
  serializeTable,
  serializeUmflussHeader,
  umflussToBild,
} from "./prosaBlocks.js";

export const refreshInteractiveCardsEffect = StateEffect.define();
export const toggleRawBlockEffect = StateEffect.define();

function encodeAssetPath(relPath) {
  return String(relPath || "")
    .replace(/^\/+/, "")
    .split("/")
    .map((seg) => encodeURIComponent(seg))
    .join("/");
}

function buildImgUrl(cardCtx, relPath) {
  const base = cardCtx.getAssetBaseUrl();
  if (!base || !relPath) return "";
  return `${base}/${encodeAssetPath(relPath)}`;
}

function replaceRangeInView(view, from, to, insert) {
  const safeFrom = Math.max(0, Math.min(from, view.state.doc.length));
  const safeTo = Math.max(safeFrom, Math.min(to, view.state.doc.length));
  view.dispatch({
    changes: { from: safeFrom, to: safeTo, insert },
  });
}

function makeToolbarBtn(label, active, onClick, title = "") {
  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "sm-card-btn";
  if (active) btn.classList.add("is-active");
  btn.textContent = label;
  if (title) btn.title = title;
  btn.addEventListener("mousedown", (e) => {
    e.preventDefault();
    e.stopPropagation();
  });
  btn.addEventListener("click", (e) => {
    e.preventDefault();
    e.stopPropagation();
    onClick();
  });
  return btn;
}

function makeThumbElement(cardCtx, relPath, altText, view) {
  const url = buildImgUrl(cardCtx, relPath);
  const wrap = document.createElement("div");
  wrap.className = "sm-card-img-wrap";

  if (!url || !cardCtx.getProjectDir()) {
    const ph = document.createElement("div");
    ph.className = "sm-card-img-missing";
    ph.textContent = relPath || "Bild";
    wrap.append(ph);
    return wrap;
  }

  const img = document.createElement("img");
  img.className = "sm-card-img";
  img.src = url;
  img.alt = altText || relPath;
  img.loading = "lazy";
  img.addEventListener("load", () => {
    view?.requestMeasure();
  });
  img.addEventListener("error", () => {
    wrap.innerHTML = "";
    const ph = document.createElement("div");
    ph.className = "sm-card-img-missing";
    ph.textContent = `Bild nicht gefunden: ${relPath}`;
    wrap.append(ph);
    view?.requestMeasure();
  });
  wrap.append(img);
  return wrap;
}

function makeCaptionInput(value, placeholder, onCommit) {
  const input = document.createElement("input");
  input.type = "text";
  input.className = "sm-card-caption";
  input.value = value || "";
  input.placeholder = placeholder;
  input.addEventListener("mousedown", (e) => e.stopPropagation());
  input.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Enter") {
      e.preventDefault();
      input.blur();
    }
  });
  input.addEventListener("blur", () => {
    if (input.value !== (value || "")) {
      onCommit(input.value);
    }
  });
  return input;
}

function wrapBlockShell(child, extraClass = "sm-block-shell-card") {
  const shell = document.createElement("div");
  shell.className = extraClass ? `sm-block-shell ${extraClass}` : "sm-block-shell";
  shell.append(child);
  return shell;
}

function toggleRaw(view, key) {
  view.dispatch({
    effects: toggleRawBlockEffect.of(key),
  });
}

function notizSig(n) {
  return n ? `${n.from}:${n.to}:${n.prio}:${n.erledigt}:${n.body1}` : "";
}

function makeNotizBtn(blockFrom, attachedNotiz, view) {
  const btn = makeToolbarBtn("💬", Boolean(attachedNotiz), () => {
    attachOrEditCardNotiz(view, blockFrom, btn, openNotizPopover);
  }, attachedNotiz ? "Karten-Notiz bearbeiten" : "Notiz an diese Karte heften");
  btn.classList.add("sm-card-notiz-btn");
  return btn;
}

function appendPostitIfAny(card, attachedNotiz, view) {
  if (!attachedNotiz) return;
  const badge = createCardNotizBadge(attachedNotiz, view, openNotizPopover);
  if (badge) card.prepend(badge);
}

class BildCardWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version, attachedNotiz = null) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
    this.attachedNotiz = attachedNotiz;
  }

  eq(other) {
    return (
      other instanceof BildCardWidget &&
      this.block.from === other.block.from &&
      this.block.to === other.block.to &&
      this.version === other.version &&
      notizSig(this.attachedNotiz) === notizSig(other.attachedNotiz) &&
      JSON.stringify(this.block.data) === JSON.stringify(other.block.data)
    );
  }

  toDOM(view) {
    const { data, from, to } = this.block;
    const align = data.align || "mitte";
    const card = document.createElement("div");
    card.className = `sm-card sm-card-bild align-${align}`;

    const inner = document.createElement("div");
    inner.className = "sm-card-bild-inner";
    inner.style.width = data.width || "60%";

    const toolbar = document.createElement("div");
    toolbar.className = "sm-card-toolbar";

    const update = (patch) => {
      const next = serializeBild({ ...data, ...patch });
      replaceRangeInView(view, from, to, next);
    };

    toolbar.append(
      makeToolbarBtn("Links", align === "links", () => update({ align: "links" })),
      makeToolbarBtn("Mitte", align === "mitte", () => update({ align: "mitte" })),
      makeToolbarBtn("Rechts", align === "rechts", () => update({ align: "rechts" })),
      makeToolbarBtn("Umfluss", false, () => {
        replaceRangeInView(view, from, to, bildToUmfluss(data));
      }),
    );

    const sep = document.createElement("span");
    sep.className = "sm-card-sep";
    toolbar.append(sep);

    for (const w of ["35%", "60%", "100%"]) {
      toolbar.append(
        makeToolbarBtn(w, !data.ausbruch && (data.width || "60%") === w, () =>
          update({ width: w, ausbruch: "" }),
        ),
      );
    }

    const sep2 = document.createElement("span");
    sep2.className = "sm-card-sep";
    toolbar.append(
      sep2,
      makeToolbarBtn(
        "Außen",
        data.ausbruch === "aussen",
        () => update({ ausbruch: data.ausbruch === "aussen" ? "" : "aussen" }),
        "In den Außenrand ausbrechen",
      ),
      makeToolbarBtn(
        "Rand",
        data.ausbruch === "rand",
        () => update({ ausbruch: data.ausbruch === "rand" ? "" : "rand" }),
        "Über volle Papierbreite ausbrechen",
      ),
      makeToolbarBtn(
        "2-Sp.",
        data.spalten === "alle",
        () => update({ spalten: data.spalten === "alle" ? "" : "alle" }),
        "Im Zweispaltensatz über beide Spalten setzen",
      ),
    );

    toolbar.append(
      makeNotizBtn(from, this.attachedNotiz, view),
      makeToolbarBtn("</>", false, () => toggleRaw(view, this.blockKey), "Typst-Quelltext anzeigen"),
    );

    inner.append(
      toolbar,
      makeThumbElement(this.cardCtx, data.path, data.caption, view),
      makeCaptionInput(data.caption, "Bildunterschrift hinzufügen…", (caption) => {
        update({ caption });
      }),
    );

    card.append(inner);
    appendPostitIfAny(card, this.attachedNotiz, view);
    return wrapBlockShell(card, "sm-block-shell-card");
  }

  ignoreEvent() {
    return true;
  }
}

class BildreiheCardWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version, attachedNotiz = null) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
    this.attachedNotiz = attachedNotiz;
  }

  eq(other) {
    return (
      other instanceof BildreiheCardWidget &&
      this.block.from === other.block.from &&
      this.block.to === other.block.to &&
      this.version === other.version &&
      notizSig(this.attachedNotiz) === notizSig(other.attachedNotiz) &&
      JSON.stringify(this.block.data) === JSON.stringify(other.block.data)
    );
  }

  toDOM(view) {
    const { data, from, to } = this.block;
    const items = data.items || [];
    const card = document.createElement("div");
    card.className = "sm-card sm-card-reihe";

    const bar = document.createElement("div");
    bar.className = "sm-card-toolbar sm-card-toolbar-static";

    const label = document.createElement("span");
    label.className = "sm-card-label";
    label.textContent = `Bild-Reihe (${items.length})`;

    const actions = document.createElement("div");
    actions.className = "sm-card-actions";
    actions.append(
      makeToolbarBtn("+ Bild", false, async () => {
        const added = await this.cardCtx.pickAndImportImages(false);
        if (!added || added.length === 0) return;
        const nextItems = [...items, ...added.map((p) => ({ path: p, caption: "" }))];
        replaceRangeInView(view, from, to, serializeBildreihe(nextItems));
      }),
      makeNotizBtn(from, this.attachedNotiz, view),
      makeToolbarBtn("</>", false, () => toggleRaw(view, this.blockKey), "Typst-Quelltext anzeigen"),
    );

    bar.append(label, actions);

    const grid = document.createElement("div");
    grid.className = "sm-reihe-grid";
    grid.style.gridTemplateColumns = `repeat(${Math.max(1, items.length)}, minmax(0, 1fr))`;

    items.forEach((item, idx) => {
      const cell = document.createElement("div");
      cell.className = "sm-reihe-item";

      const itemBar = document.createElement("div");
      itemBar.className = "sm-reihe-item-bar";

      const moveLeft = makeToolbarBtn("←", false, () => {
        if (idx === 0) return;
        const next = [...items];
        [next[idx - 1], next[idx]] = [next[idx], next[idx - 1]];
        replaceRangeInView(view, from, to, serializeBildreihe(next));
      });
      moveLeft.disabled = idx === 0;

      const moveRight = makeToolbarBtn("→", false, () => {
        if (idx >= items.length - 1) return;
        const next = [...items];
        [next[idx], next[idx + 1]] = [next[idx + 1], next[idx]];
        replaceRangeInView(view, from, to, serializeBildreihe(next));
      });
      moveRight.disabled = idx >= items.length - 1;

      const removeBtn = makeToolbarBtn("×", false, () => {
        const next = items.filter((_, i) => i !== idx);
        const replacement =
          next.length === 0
            ? ""
            : next.length === 1
              ? serializeBild({ path: next[0].path, caption: next[0].caption })
              : serializeBildreihe(next);
        replaceRangeInView(view, from, to, replacement);
      }, "Bild entfernen");

      itemBar.append(moveLeft, moveRight, removeBtn);

      cell.append(
        itemBar,
        makeThumbElement(this.cardCtx, item.path, item.caption, view),
        makeCaptionInput(item.caption, "Beschriftung…", (caption) => {
          const next = items.map((it, i) => (i === idx ? { ...it, caption } : it));
          replaceRangeInView(view, from, to, serializeBildreihe(next));
        }),
      );
      grid.append(cell);
    });

    card.append(bar, grid);
    appendPostitIfAny(card, this.attachedNotiz, view);
    return wrapBlockShell(card, "sm-block-shell-card");
  }

  ignoreEvent() {
    return true;
  }
}

class UmflussHeaderWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version, attachedNotiz = null) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
    this.attachedNotiz = attachedNotiz;
  }

  eq(other) {
    return (
      other instanceof UmflussHeaderWidget &&
      this.block.headerFrom === other.block.headerFrom &&
      this.block.headerTo === other.block.headerTo &&
      this.version === other.version &&
      notizSig(this.attachedNotiz) === notizSig(other.attachedNotiz) &&
      JSON.stringify(this.block.data) === JSON.stringify(other.block.data)
    );
  }

  toDOM(view) {
    const { data, headerFrom, headerTo, bodyFrom, bodyTo, from, to } = this.block;
    const badge = document.createElement("div");
    badge.className = "sm-card sm-card-umfluss-head";

    const updateHeader = (patch) => {
      const next = serializeUmflussHeader({ ...data, ...patch });
      replaceRangeInView(view, headerFrom, headerTo, next);
    };

    const thumb = makeThumbElement(this.cardCtx, data.path, data.caption, view);
    thumb.classList.add("sm-umfluss-thumb");

    const info = document.createElement("div");
    info.className = "sm-umfluss-info";

    const toolbar = document.createElement("div");
    toolbar.className = "sm-card-toolbar sm-card-toolbar-static";

    const lbl = document.createElement("span");
    lbl.className = "sm-card-label";
    lbl.textContent = "Umfluss";

    const controls = document.createElement("div");
    controls.className = "sm-card-actions";
    controls.append(
      makeToolbarBtn("Links", data.side !== "rechts", () => updateHeader({ side: "links" })),
      makeToolbarBtn("Rechts", data.side === "rechts", () => updateHeader({ side: "rechts" })),
      makeToolbarBtn("35%", data.width === "35%", () => updateHeader({ width: "35%" })),
      makeToolbarBtn("50%", data.width === "50%", () => updateHeader({ width: "50%" })),
      makeToolbarBtn("Als Bild", false, () => {
        const bodyText = view.state.sliceDoc(bodyFrom, bodyTo);
        replaceRangeInView(view, from, to, umflussToBild(data, bodyText));
      }),
      makeNotizBtn(headerFrom, this.attachedNotiz, view),
      makeToolbarBtn("</>", false, () => toggleRaw(view, this.blockKey), "Typst-Quelltext anzeigen"),
    );

    toolbar.append(lbl, controls);
    info.append(
      toolbar,
      makeCaptionInput(data.caption, "Bildunterschrift (Fließtext darunter bleibt direkt editierbar)…", (caption) => {
        updateHeader({ caption });
      }),
    );

    badge.append(thumb, info);
    appendPostitIfAny(badge, this.attachedNotiz, view);
    return wrapBlockShell(badge, "sm-block-shell-umfluss");
  }

  ignoreEvent() {
    return true;
  }
}

class UmflussEndWidget extends WidgetType {
  eq(other) {
    return other instanceof UmflussEndWidget;
  }

  toDOM() {
    const pill = document.createElement("span");
    pill.className = "sm-umfluss-end";
    pill.textContent = "Ende Umfluss";
    return pill;
  }

  ignoreEvent() {
    return true;
  }
}

class InlineTableWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version, attachedNotiz = null) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
    this.attachedNotiz = attachedNotiz;
  }

  eq(other) {
    return (
      other instanceof InlineTableWidget &&
      this.block.from === other.block.from &&
      this.block.to === other.block.to &&
      this.version === other.version &&
      notizSig(this.attachedNotiz) === notizSig(other.attachedNotiz) &&
      JSON.stringify(this.block.data) === JSON.stringify(other.block.data)
    );
  }

  renderTablePreview(tableData, isNested = false) {
    const table = document.createElement("table");
    const stil = tableData.stil || "default";
    const hasZebra = tableData.zebra === true || tableData.zebra === "rows" || tableData.zebra === "cols";
    table.className = isNested
      ? "sm-preview-table sm-preview-table-nested"
      : `sm-preview-table is-style-${stil}${hasZebra ? " is-zebra" : ""}`;
    const colAligns = Array.isArray(tableData.alignments) ? tableData.alignments : [];
    const rawAlign = String(tableData.ausrichtung || "").trim();
    const fallbackAlign =
      rawAlign === "center" || rawAlign === "mitte"
        ? "center"
        : rawAlign === "right" || rawAlign === "rechts"
          ? "right"
          : rawAlign === "left" || rawAlign === "links"
            ? "left"
            : "";

    const thead = document.createElement("thead");
    const tbody = document.createElement("tbody");
    const tfoot = document.createElement("tfoot");
    const grid = tableData.grid;
    const hdrRows = isNested
      ? 0
      : Math.max(0, Math.min(Number.isFinite(Number(tableData.headerRows)) ? Number(tableData.headerRows) : 1, (grid || tableData.rows || []).length));
    const hasFooter = !isNested && Boolean(tableData.hasFooter) && (grid || tableData.rows || []).length >= hdrRows + 1;

    const applyAlign = (el, cIdx) => {
      const a = colAligns[cIdx];
      if (a === "left" || a === "center" || a === "right") el.style.textAlign = a;
      else if (fallbackAlign) el.style.textAlign = fallbackAlign;
    };

    if (grid && Array.isArray(grid)) {
      grid.forEach((row, rIdx) => {
        const isHead = rIdx < hdrRows;
        const isFoot = hasFooter && rIdx === grid.length - 1;
        const tr = document.createElement("tr");
        for (let cIdx = 0; cIdx < tableData.columns; cIdx += 1) {
          const cell = row[cIdx];
          if (!cell || cell.coveredBy) continue;
          const el = document.createElement(isHead ? "th" : "td");
          if (isFoot) el.style.fontWeight = "700";
          applyAlign(el, cIdx);
          if (cell.colspan > 1) el.colSpan = cell.colspan;
          if (cell.rowspan > 1) el.rowSpan = cell.rowspan;
          if (cell.nested) {
            el.append(this.renderTablePreview(cell.nested, true));
          } else {
            el.textContent = String(cell.text || "").replace(/^\*|\*$/g, "");
          }
          tr.append(el);
        }
        (isHead ? thead : isFoot ? tfoot : tbody).append(tr);
      });
      if (thead.childNodes.length > 0) table.append(thead);
      if (tbody.childNodes.length > 0) table.append(tbody);
      if (tfoot.childNodes.length > 0) table.append(tfoot);
      return table;
    }

    const plainRows = tableData.rows || [];
    plainRows.forEach((row, rIdx) => {
      const isHead = rIdx < hdrRows;
      const isFoot = hasFooter && rIdx === plainRows.length - 1;
      const tr = document.createElement("tr");
      row.forEach((cell, cIdx) => {
        const el = document.createElement(isHead ? "th" : "td");
        if (isFoot) el.style.fontWeight = "700";
        applyAlign(el, cIdx);
        el.textContent = String(cell || "").replace(/^\*|\*$/g, "");
        tr.append(el);
      });
      (isHead ? thead : isFoot ? tfoot : tbody).append(tr);
    });
    if (thead.childNodes.length > 0) table.append(thead);
    if (tbody.childNodes.length > 0) table.append(tbody);
    if (tfoot.childNodes.length > 0) table.append(tfoot);
    return table;
  }

  toDOM(view) {
    const { data, from, to } = this.block;
    const card = document.createElement("div");
    card.className = "sm-card sm-card-table";

    const bar = document.createElement("div");
    bar.className = "sm-card-toolbar sm-card-toolbar-static";

    const rowCount = data.grid ? data.grid.length : (data.rows?.length || 1);
    const label = document.createElement("span");
    label.className = "sm-card-label";
    const titlePart = data.titel ? ` · ${data.titel}` : "";
    label.textContent = `Tabelle (${rowCount}×${Math.max(1, data.columns || 1)})${titlePart}`;
    if (hasTableStyleOverrides(data)) {
      const badge = document.createElement("span");
      badge.className = "sm-card-badge-override";
      badge.textContent = "Stil";
      badge.title = "Diese Tabelle überschreibt den Projekt-Tabellenstandard";
      label.append(badge);
    }

    const actions = document.createElement("div");
    actions.className = "sm-card-actions";
    actions.append(
      makeToolbarBtn("Bearbeiten", false, () => {
        if (this.cardCtx?.openTableEditor) {
          this.cardCtx.openTableEditor(data, (nextTypst) => {
            replaceRangeInView(view, from, to, nextTypst);
          });
        } else {
          toggleRaw(view, this.blockKey);
        }
      }, "In der Tabellen-Werkstatt 3.0 bearbeiten"),
      makeNotizBtn(from, this.attachedNotiz, view),
      makeToolbarBtn("</>", false, () => toggleRaw(view, this.blockKey), "Typst-Quelltext anzeigen"),
    );

    bar.append(label, actions);
    card.append(bar);

    const scroll = document.createElement("div");
    scroll.className = "sm-table-scroll";
    scroll.append(this.renderTablePreview(data, false));
    card.append(scroll);
    appendPostitIfAny(card, this.attachedNotiz, view);

    return wrapBlockShell(card, "sm-block-shell-card");
  }

  ignoreEvent() {
    return true;
  }
}

class CsvCardWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version, attachedNotiz = null) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
    this.attachedNotiz = attachedNotiz;
  }

  eq(other) {
    return (
      other instanceof CsvCardWidget &&
      this.block.from === other.block.from &&
      this.block.to === other.block.to &&
      this.version === other.version &&
      notizSig(this.attachedNotiz) === notizSig(other.attachedNotiz) &&
      JSON.stringify(this.block.data) === JSON.stringify(other.block.data)
    );
  }

  toDOM(view) {
    const { data, from, to } = this.block;
    const card = document.createElement("div");
    card.className = "sm-card sm-card-csv";

    const bar = document.createElement("div");
    bar.className = "sm-card-toolbar sm-card-toolbar-static";

    const label = document.createElement("span");
    label.className = "sm-card-label";
    label.textContent = `CSV · ${data.path}`;

    const actions = document.createElement("div");
    actions.className = "sm-card-actions";
    actions.append(
      makeToolbarBtn("Tabelle bearbeiten", false, () => {
        this.cardCtx.openCsvEditor(data.path);
      }),
      makeToolbarBtn(
        "2-Sp.",
        data.spalten === "alle",
        () =>
          replaceRangeInView(
            view,
            from,
            to,
            serializeCsvTabelle({
              ...data,
              spalten: data.spalten === "alle" ? "" : "alle",
            }),
          ),
        "Im Zweispaltensatz über beide Spalten setzen",
      ),
      makeNotizBtn(from, this.attachedNotiz, view),
      makeToolbarBtn("</>", false, () => toggleRaw(view, this.blockKey), "Typst-Quelltext anzeigen"),
    );

    bar.append(label, actions);

    const titleInput = makeCaptionInput(data.title, "Tabellentitel (optional)…", (title) => {
      replaceRangeInView(view, from, to, serializeCsvTabelle({ ...data, title }));
    });

    const previewHost = document.createElement("div");
    previewHost.className = "sm-table-scroll";

    const projectDir = this.cardCtx.getProjectDir();
    if (!projectDir) {
      const hint = document.createElement("div");
      hint.className = "sm-card-img-missing";
      hint.textContent = "Dokument zuerst speichern, um die CSV-Vorschau zu laden.";
      previewHost.append(hint);
    } else {
      const loading = document.createElement("div");
      loading.className = "cm-block-widget-status";
      loading.textContent = "Lade Vorschau…";
      previewHost.append(loading);

      this.cardCtx
        .readCsvPreview(projectDir, data.path, 5)
        .then((preview) => {
          previewHost.innerHTML = "";
          const table = document.createElement("table");
          table.className = "sm-preview-table";
          preview.rows.forEach((row, rIdx) => {
            const tr = document.createElement("tr");
            row.forEach((cell) => {
              const td = document.createElement(rIdx === 0 ? "th" : "td");
              td.textContent = cell;
              tr.append(td);
            });
            table.append(tr);
          });
          previewHost.append(table);

          if (preview.total_rows > preview.rows.length) {
            const more = document.createElement("div");
            more.className = "sm-card-meta";
            more.textContent = `… insgesamt ${preview.total_rows} Zeilen`;
            previewHost.append(more);
          }
          view?.requestMeasure();
        })
        .catch((err) => {
          previewHost.innerHTML = "";
          const errEl = document.createElement("div");
          errEl.className = "cm-block-widget-error";
          errEl.textContent = `CSV-Fehler: ${err}`;
          previewHost.append(errEl);
          view?.requestMeasure();
        });
    }

    card.append(bar, titleInput, previewHost);
    appendPostitIfAny(card, this.attachedNotiz, view);
    return wrapBlockShell(card, "sm-block-shell-card");
  }

  ignoreEvent() {
    return true;
  }
}

class RezeptCardWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version, attachedNotiz) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
    this.attachedNotiz = attachedNotiz;
  }

  eq(other) {
    return (
      other instanceof RezeptCardWidget &&
      other.version === this.version &&
      other.block.from === this.block.from &&
      other.block.to === this.block.to &&
      other.block.raw === this.block.raw &&
      (other.attachedNotiz?.raw || "") === (this.attachedNotiz?.raw || "")
    );
  }

  toDOM(view) {
    const data = this.block.data;
    const card = document.createElement("div");
    card.className = "sm-card sm-rezept-card";

    const toolbar = document.createElement("div");
    toolbar.className = "sm-card-toolbar";

    const titleEl = document.createElement("span");
    titleEl.className = "sm-rezept-title";
    titleEl.textContent = data.titel || data.path.split("/").pop().replace(/\.cook$/i, "").replace(/[_-]/g, " ");

    const servWrap = document.createElement("div");
    servWrap.className = "sm-rezept-servings";
    let curServings = data.portionen || 4;
    const servLabel = document.createElement("span");
    servLabel.className = "sm-rezept-serv-val";
    servLabel.textContent = `${curServings} Port.`;

    const btnMinus = makeToolbarBtn("−", false, () => {
      const next = Math.max(1, curServings - 1);
      if (next === curServings) return;
      curServings = next;
      const updated = serializeRezept({ ...data, portionen: next });
      replaceRangeInView(view, this.block.from, this.block.to, updated);
    }, "Portionen verringern");
    const btnPlus = makeToolbarBtn("+", false, () => {
      const next = Math.min(99, curServings + 1);
      curServings = next;
      const updated = serializeRezept({ ...data, portionen: next });
      replaceRangeInView(view, this.block.from, this.block.to, updated);
    }, "Portionen erhöhen");
    servWrap.append(btnMinus, servLabel, btnPlus);

    const isAbsPath = /^([a-zA-Z]:[\\/]|\/)/.test(data.path || "");
    const projDir = this.cardCtx.getProjectDir?.();
    const useStandalone = isAbsPath || !projDir;

    const btnEdit = makeToolbarBtn("Bearbeiten", false, () => {
      this.cardCtx.openRecipeEditor?.(data.path, curServings, { isStandalone: useStandalone });
    }, "Rezept im .cook-Editor öffnen");
    const btnRaw = makeToolbarBtn("</>", false, () => toggleRaw(view, this.blockKey), "Als Typst-Quelltext anzeigen");
    const btnNotiz = makeToolbarBtn("Notiz", Boolean(this.attachedNotiz), () => {
      attachOrEditCardNotiz(view, this.block.from, this.attachedNotiz, () => {});
    }, "Notiz anhängen");

    toolbar.append(titleEl, servWrap, btnEdit, btnNotiz, btnRaw);
    card.append(toolbar);

    if (this.attachedNotiz) {
      card.append(createCardNotizBadge(this.attachedNotiz, (el) => openNotizPopover(view, el, this.attachedNotiz)));
    }

    const body = document.createElement("div");
    body.className = "sm-rezept-body";
    if (data.bild) {
      const thumb = makeThumbElement(this.cardCtx, data.bild, titleEl.textContent, view);
      thumb.classList.add("sm-rezept-thumb");
      body.append(thumb);
    }

    const info = document.createElement("div");
    info.className = "sm-rezept-info";
    const metaEl = document.createElement("div");
    metaEl.className = "sm-rezept-meta";
    metaEl.textContent = `Lade ${data.path}…`;
    const ingEl = document.createElement("div");
    ingEl.className = "sm-rezept-ingredients";
    const badgesEl = document.createElement("div");
    badgesEl.className = "sm-rezept-badges";
    info.append(metaEl, ingEl, badgesEl);
    body.append(info);
    card.append(body);

    const previewPromise =
      useStandalone && this.cardCtx.parseStandaloneRecipe
        ? this.cardCtx.parseStandaloneRecipe({
            absPath: data.path,
            targetServings: data.portionen || null,
          })
        : !useStandalone && this.cardCtx.parseRecipePreview
          ? this.cardCtx.parseRecipePreview({
              projectDir: projDir,
              relPath: data.path,
              targetServings: data.portionen || null,
            })
          : null;

    if (previewPromise) {
      previewPromise
        .then((payload) => {
          if (!card.isConnected) return;
          const r = payload?.recipe;
          if (!r) return;
          if (!data.titel && r.title) titleEl.textContent = r.title;
          if (!data.portionen && r.servings) {
            curServings = r.servings;
            servLabel.textContent = `${curServings} Port.`;
          }
          const parts = [];
          if (r.prep_time) parts.push(`Vorb. ${r.prep_time}`);
          if (r.cook_time) parts.push(`Kochen ${r.cook_time}`);
          if (r.course) parts.push(r.course);
          parts.push(`${r.ingredients.length} Zutaten`);
          metaEl.textContent = parts.join(" · ");

          ingEl.innerHTML = "";
          const shown = r.ingredients.slice(0, 8);
          for (const ing of shown) {
            const chip = document.createElement("span");
            chip.className = "sm-rezept-ing-chip";
            chip.textContent = ing.quantity ? `${ing.quantity} ${ing.display_name}` : ing.display_name;
            ingEl.append(chip);
          }
          if (r.ingredients.length > shown.length) {
            const more = document.createElement("span");
            more.className = "sm-rezept-ing-more";
            more.textContent = `+${r.ingredients.length - shown.length} weitere`;
            ingEl.append(more);
          }

          badgesEl.innerHTML = "";
          for (const wk of payload.warenkunde || []) {
            const badge = document.createElement("button");
            badge.type = "button";
            badge.className = "sm-warenkunde-badge";
            const bits = [wk.title];
            if (wk.saison) bits.push(`Saison: ${wk.saison}`);
            if (wk.lagerung) bits.push(`Lager: ${wk.lagerung}`);
            if (wk.ersatz) bits.push(`Ersatz: ${wk.ersatz}`);
            badge.textContent = `◈ ${bits.join(" · ")}`;
            badge.title = `Warenkunde-Zettel „${wk.title}“ öffnen`;
            badge.addEventListener("mousedown", (e) => {
              e.preventDefault();
              e.stopPropagation();
            });
            badge.addEventListener("click", (e) => {
              e.preventDefault();
              e.stopPropagation();
              this.cardCtx.openTaxoCardById?.(wk.card_id);
            });
            badgesEl.append(badge);
          }
          view?.requestMeasure();
        })
        .catch((err) => {
          if (!card.isConnected) return;
          metaEl.textContent = `Fehler: ${err}`;
          metaEl.classList.add("is-error");
        });
    } else {
      metaEl.textContent = data.path;
    }

    return wrapBlockShell(card);
  }

  ignoreEvent() {
    return true;
  }
}

class CollapseRawBarWidget extends WidgetType {
  constructor(blockKey, label) {
    super();
    this.blockKey = blockKey;
    this.label = label;
  }

  eq(other) {
    return other instanceof CollapseRawBarWidget && other.blockKey === this.blockKey;
  }

  toDOM(view) {
    const bar = document.createElement("div");
    bar.className = "sm-raw-toggle-bar";
    const info = document.createElement("span");
    info.textContent = `${this.label} (Quelltext)`;
    const btn = makeToolbarBtn("Als Karte anzeigen", true, () => toggleRaw(view, this.blockKey));
    bar.append(info, btn);
    return wrapBlockShell(bar, "sm-block-shell-raw");
  }

  ignoreEvent() {
    return true;
  }
}

function selectionTouchesRange(selection, from, to) {
  for (const r of selection.ranges) {
    if (r.to >= from && r.from <= to) return true;
  }
  return false;
}

function buildInteractiveDecorations(state, rawKeys, cardCtx, version) {
  const text = state.doc.toString();
  const blocks = scanProsaBlocks(text);
  const ranges = [];

  for (const block of blocks) {
    const key = `${block.kind}:${block.from}`;
    if (rawKeys.has(key)) {
      ranges.push(
        Decoration.widget({
          widget: new CollapseRawBarWidget(key, `#${block.kind}`),
          block: true,
          side: -1,
        }).range(block.from),
      );
      continue;
    }

    const anchorPos = block.kind === "umfluss" ? block.headerFrom : block.from;
    const rawNotiz = findAttachedNotizBefore(text, anchorPos);
    const attachedActive = rawNotiz && selectionTouchesRange(state.selection, rawNotiz.from, rawNotiz.to);
    const replaceStart = rawNotiz && !attachedActive ? rawNotiz.from : anchorPos;
    const widgetNotiz = rawNotiz && !attachedActive ? rawNotiz : null;

    if (block.kind === "bild") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new BildCardWidget(block, key, cardCtx, version, widgetNotiz),
        }).range(replaceStart, block.to),
      );
    } else if (block.kind === "bildreihe") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new BildreiheCardWidget(block, key, cardCtx, version, widgetNotiz),
        }).range(replaceStart, block.to),
      );
    } else if (block.kind === "umfluss") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new UmflussHeaderWidget(block, key, cardCtx, version, widgetNotiz),
        }).range(replaceStart, block.headerTo),
      );
      ranges.push(
        Decoration.replace({
          widget: new UmflussEndWidget(),
        }).range(block.closeFrom, block.closeTo),
      );
    } else if (block.kind === "table") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new InlineTableWidget(block, key, cardCtx, version, widgetNotiz),
        }).range(replaceStart, block.to),
      );
    } else if (block.kind === "csv-tabelle") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new CsvCardWidget(block, key, cardCtx, version, widgetNotiz),
        }).range(replaceStart, block.to),
      );
    } else if (block.kind === "rezept") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new RezeptCardWidget(block, key, cardCtx, version, widgetNotiz),
        }).range(replaceStart, block.to),
      );
    }
  }

  return Decoration.set(ranges, true);
}

/**
 * CodeMirror-6-StateField für interaktive Bild-, Bildreihen-, Umfluss-, Tabellen- und CSV-Karten.
 */
export function createInteractiveCardsExtension(cardCtx) {
  const field = StateField.define({
    create(state) {
      const rawKeys = new Set();
      const version = 1;
      return {
        rawKeys,
        version,
        decorations: buildInteractiveDecorations(state, rawKeys, cardCtx, version),
      };
    },
    update(val, tr) {
      let rawKeys = val.rawKeys;
      let version = val.version;
      let changed = tr.docChanged || tr.selection;

      for (const eff of tr.effects) {
        if (eff.is(toggleRawBlockEffect)) {
          rawKeys = new Set(rawKeys);
          if (rawKeys.has(eff.value)) rawKeys.delete(eff.value);
          else rawKeys.add(eff.value);
          changed = true;
        } else if (eff.is(refreshInteractiveCardsEffect)) {
          version += 1;
          changed = true;
        }
      }

      if (!changed) return val;
      return {
        rawKeys,
        version,
        decorations: buildInteractiveDecorations(tr.state, rawKeys, cardCtx, version),
      };
    },
    provide: (f) => EditorView.decorations.from(f, (v) => v.decorations),
  });

  return field;
}
