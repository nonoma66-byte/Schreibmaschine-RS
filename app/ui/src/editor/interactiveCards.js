import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType } from "@codemirror/view";

import {
  bildToUmfluss,
  scanProsaBlocks,
  serializeBild,
  serializeBildreihe,
  serializeCsvTabelle,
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

function toggleRaw(view, key) {
  view.dispatch({
    effects: toggleRawBlockEffect.of(key),
  });
}

class BildCardWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
  }

  eq(other) {
    return (
      other instanceof BildCardWidget &&
      this.block.from === other.block.from &&
      this.block.to === other.block.to &&
      this.version === other.version &&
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
        makeToolbarBtn(w, (data.width || "60%") === w, () => update({ width: w })),
      );
    }

    toolbar.append(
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
    return card;
  }

  ignoreEvent() {
    return true;
  }
}

class BildreiheCardWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
  }

  eq(other) {
    return (
      other instanceof BildreiheCardWidget &&
      this.block.from === other.block.from &&
      this.block.to === other.block.to &&
      this.version === other.version &&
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
    return card;
  }

  ignoreEvent() {
    return true;
  }
}

class UmflussHeaderWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
  }

  eq(other) {
    return (
      other instanceof UmflussHeaderWidget &&
      this.block.headerFrom === other.block.headerFrom &&
      this.block.headerTo === other.block.headerTo &&
      this.version === other.version &&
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
    return badge;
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
  constructor(block, blockKey, version) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.version = version;
  }

  eq(other) {
    return (
      other instanceof InlineTableWidget &&
      this.block.from === other.block.from &&
      this.block.to === other.block.to &&
      this.version === other.version &&
      JSON.stringify(this.block.data) === JSON.stringify(other.block.data)
    );
  }

  toDOM(view) {
    const { data, from, to } = this.block;
    const card = document.createElement("div");
    card.className = "sm-card sm-card-table";

    let editing = false;
    let draftRows = data.rows.map((r) => [...r]);

    const render = () => {
      card.innerHTML = "";
      const bar = document.createElement("div");
      bar.className = "sm-card-toolbar sm-card-toolbar-static";

      const label = document.createElement("span");
      label.className = "sm-card-label";
      label.textContent = `Tabelle (${draftRows.length}×${Math.max(1, draftRows[0]?.length || data.columns)})`;

      const actions = document.createElement("div");
      actions.className = "sm-card-actions";

      if (editing) {
        actions.append(
          makeToolbarBtn("+ Zeile", false, () => {
            const cols = draftRows[0]?.length || data.columns || 2;
            draftRows.push(Array(cols).fill(""));
            render();
          }),
          makeToolbarBtn("+ Spalte", false, () => {
            draftRows = draftRows.map((r) => [...r, ""]);
            render();
          }),
          makeToolbarBtn("− Zeile", false, () => {
            if (draftRows.length > 1) {
              draftRows.pop();
              render();
            }
          }),
          makeToolbarBtn("− Spalte", false, () => {
            if ((draftRows[0]?.length || 0) > 1) {
              draftRows = draftRows.map((r) => r.slice(0, -1));
              render();
            }
          }),
          makeToolbarBtn("Übernehmen", true, () => {
            const cols = Math.max(1, draftRows[0]?.length || data.columns);
            replaceRangeInView(view, from, to, serializeTable({ columns: cols, rows: draftRows }));
          }),
          makeToolbarBtn("Abbrechen", false, () => {
            draftRows = data.rows.map((r) => [...r]);
            editing = false;
            render();
          }),
        );
      } else {
        actions.append(
          makeToolbarBtn("Bearbeiten", false, () => {
            editing = true;
            render();
          }),
          makeToolbarBtn("</>", false, () => toggleRaw(view, this.blockKey), "Typst-Quelltext anzeigen"),
        );
      }

      bar.append(label, actions);
      card.append(bar);

      const scroll = document.createElement("div");
      scroll.className = "sm-table-scroll";
      const table = document.createElement("table");
      table.className = "sm-preview-table";

      draftRows.forEach((row, rIdx) => {
        const tr = document.createElement("tr");
        row.forEach((cell, cIdx) => {
          const el = document.createElement(rIdx === 0 ? "th" : "td");
          if (editing) {
            const input = document.createElement("input");
            input.type = "text";
            input.className = "sm-table-cell-input";
            input.value = cell;
            input.addEventListener("mousedown", (e) => e.stopPropagation());
            input.addEventListener("keydown", (e) => e.stopPropagation());
            input.addEventListener("input", () => {
              draftRows[rIdx][cIdx] = input.value;
            });
            el.append(input);
          } else {
            el.textContent = cell.replace(/^\*|\*$/g, "");
          }
          tr.append(el);
        });
        table.append(tr);
      });

      scroll.append(table);
      card.append(scroll);
    };

    render();
    return card;
  }

  ignoreEvent() {
    return true;
  }
}

class CsvCardWidget extends WidgetType {
  constructor(block, blockKey, cardCtx, version) {
    super();
    this.block = block;
    this.blockKey = blockKey;
    this.cardCtx = cardCtx;
    this.version = version;
  }

  eq(other) {
    return (
      other instanceof CsvCardWidget &&
      this.block.from === other.block.from &&
      this.block.to === other.block.to &&
      this.version === other.version &&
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
        })
        .catch((err) => {
          previewHost.innerHTML = "";
          const errEl = document.createElement("div");
          errEl.className = "cm-block-widget-error";
          errEl.textContent = `CSV-Fehler: ${err}`;
          previewHost.append(errEl);
        });
    }

    card.append(bar, titleInput, previewHost);
    return card;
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
    return bar;
  }

  ignoreEvent() {
    return true;
  }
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

    if (block.kind === "bild") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new BildCardWidget(block, key, cardCtx, version),
        }).range(block.from, block.to),
      );
    } else if (block.kind === "bildreihe") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new BildreiheCardWidget(block, key, cardCtx, version),
        }).range(block.from, block.to),
      );
    } else if (block.kind === "umfluss") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new UmflussHeaderWidget(block, key, cardCtx, version),
        }).range(block.headerFrom, block.headerTo),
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
          widget: new InlineTableWidget(block, key, version),
        }).range(block.from, block.to),
      );
    } else if (block.kind === "csv-tabelle") {
      ranges.push(
        Decoration.replace({
          block: true,
          widget: new CsvCardWidget(block, key, cardCtx, version),
        }).range(block.from, block.to),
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
      let changed = tr.docChanged;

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
