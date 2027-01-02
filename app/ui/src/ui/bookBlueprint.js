/**
 * Modularer Buch-Bauplan (`[[book]]`) im linken Projekt-Drawer (Spec 013).
 * Unterstützt Drag & Drop, Export-Häkchen, Status-Badges, Wortzähler,
 * + Baustein und Bearbeiten-Dialog inkl. [+ Autor]-Liste.
 */

export const BOOK_BLOCK_TYPES = [
  { type: "schmutztitel", label: "Schmutztitel", icon: "◫" },
  { type: "titel", label: "Titelblatt", icon: "T" },
  { type: "impressum", label: "Impressum", icon: "§" },
  { type: "inhalt", label: "Inhaltsverzeichnis", icon: "≡" },
  { type: "infobox", label: "Infobox", icon: "i" },
  { type: "autoren", label: "Autorenverzeichnis", icon: "A" },
  { type: "chapter", label: "Kapitel / Beitrag", icon: "¶" },
  { type: "abbildungen", label: "Abbildungsverzeichnis", icon: "◩" },
  { type: "tabellen", label: "Tabellenverzeichnis", icon: "⊞" },
  { type: "taxo_verzeichnis", label: "TaxoLang-Verzeichnis", icon: "◈" },
  { type: "zutaten_register", label: "Zutaten-Register", icon: "✿" },
  { type: "literatur", label: "Literaturverzeichnis", icon: "❝" },
  { type: "glossar", label: "Glossar", icon: "G" },
  { type: "abkuerzungen", label: "Abkürzungsverzeichnis", icon: "Abk" },
  { type: "bildnachweis", label: "Bildnachweis / Bildrechte", icon: "©" },
  { type: "register", label: "Register", icon: "R" },
  { type: "pagebreak", label: "Seitenumbruch", icon: "↵" },
  { type: "vakat", label: "Vakatseite", icon: "□" },
];

const TYPE_MAP = new Map(BOOK_BLOCK_TYPES.map((t) => [t.type, t]));

const BREAK_LABELS = {
  none: "",
  page: "Seite",
  right: "Rechts",
  left: "Links",
};

const STATUS_LABELS = {
  entwurf: "Entwurf",
  lektorat: "Lektorat",
  fertig: "Fertig",
};

function sanitizeBlockForApi(blk) {
  return {
    type: blk.type,
    include_in_export: blk.include_in_export !== false,
    break: blk.break || "none",
    numbering: blk.numbering || "inherit",
    reset_page: Boolean(blk.reset_page),
    orientation: blk.orientation || null,
    file: blk.file || null,
    title: blk.title || "",
    subtitle: blk.subtitle || "",
    section: blk.section || "",
    header_style: blk.header_style || null,
    bibliography: blk.bibliography || null,
    status: blk.status || "",
    authors: Array.isArray(blk.authors)
      ? blk.authors
          .filter((a) => a && String(a.name || "").trim())
          .map((a) => ({
            name: String(a.name || "").trim(),
            ort: String(a.ort || "").trim(),
            sort: String(a.sort || "").trim(),
          }))
      : [],
    id: blk.id || null,
    filter_category: blk.filter_category || "",
    filter_tag: blk.filter_tag || "",
    filter_parent: blk.filter_parent || "",
    layout: blk.layout || null,
    fields: Array.isArray(blk.fields)
      ? blk.fields.map((s) => String(s).trim()).filter(Boolean)
      : [],
    show_portrait: Boolean(blk.show_portrait),
    sort: blk.sort || null,
    columns: blk.columns === 1 || blk.columns === 2 ? blk.columns : null,
    column_gutter: blk.column_gutter || null,
  };
}

/**
 * Öffnet einen kompakten Bearbeiten-Dialog für einen `[[book]]`-Baustein (inkl. `[+ Autor]`-Liste).
 */
export function openBookBlockEditor(block, { isNew = false } = {}) {
  return new Promise((resolve) => {
    const backdrop = document.getElementById("book-block-modal-backdrop");
    const titleEl = document.getElementById("book-block-modal-title");
    const formEl = document.getElementById("book-block-modal-form");
    const btnClose = document.getElementById("book-block-btn-close");
    const btnCancel = document.getElementById("book-block-btn-cancel");
    const btnSave = document.getElementById("book-block-btn-save");
    if (!backdrop || !formEl) {
      resolve(null);
      return;
    }

    const working = sanitizeBlockForApi(block);
    const meta = TYPE_MAP.get(working.type) || { label: working.type };
    titleEl.textContent = isNew ? `Neuer Baustein: ${meta.label}` : `Baustein bearbeiten: ${meta.label}`;

    formEl.innerHTML = "";
    const mkField = (labelText, control) => {
      const wrap = document.createElement("label");
      wrap.className = "bb-field";
      const lbl = document.createElement("span");
      lbl.className = "field-label";
      lbl.textContent = labelText;
      wrap.append(lbl, control);
      return wrap;
    };

    const mkInput = (value, placeholder = "") => {
      const inp = document.createElement("input");
      inp.type = "text";
      inp.className = "field-control";
      inp.value = value || "";
      inp.placeholder = placeholder;
      return inp;
    };

    const mkSelect = (options, value) => {
      const sel = document.createElement("select");
      sel.className = "field-control";
      for (const [val, label] of options) {
        const opt = document.createElement("option");
        opt.value = val;
        opt.textContent = label;
        sel.append(opt);
      }
      sel.value = value || options[0][0];
      return sel;
    };

    const titleInp = mkInput(working.title, meta.label);
    const subtitleInp = mkInput(working.subtitle, "Optionaler Untertitel");
    const sectionInp = mkInput(working.section, "z. B. Aufsätze, Berichte");
    const fileInp = mkInput(working.file || "", "z. B. kapitel/01_titel.typ");
    const idInp = mkInput(working.id || "", "z. B. personen oder orte");

    const breakSel = mkSelect(
      [
        ["none", "Kein Umbruch (Fließend)"],
        ["page", "Neue Seite"],
        ["right", "Rechte Seite (mit Vakat)"],
        ["left", "Linke Seite (mit Vakat)"],
      ],
      working.break,
    );
    const numSel = mkSelect(
      [
        ["inherit", "Übernehmen"],
        ["none", "Keine Seitenzahl"],
        ["roman", "Römisch klein (i, ii, …)"],
        ["Roman", "Römisch groß (I, II, …)"],
        ["arabic", "Arabisch (1, 2, …)"],
      ],
      working.numbering,
    );
    const orientSel = mkSelect(
      [
        ["", "Projektstandard"],
        ["portrait", "Hochformat"],
        ["landscape", "Querformat"],
      ],
      working.orientation || "",
    );
    const colsSel = mkSelect(
      [
        ["", "Projektstandard"],
        ["1", "1 Spalte"],
        ["2", "2 Spalten"],
      ],
      working.columns ? String(working.columns) : "",
    );
    const gutterInp = mkInput(working.column_gutter || "", "z. B. 5mm");
    const hstyleSel = mkSelect(
      [
        ["simple", "Einfache Überschrift"],
        ["block", "Kopfblock (Jahrbuch S. 1)"],
        ["cover", "Eigene Kapitel-Startseite"],
      ],
      working.header_style || "simple",
    );
    const bibSel = mkSelect(
      [
        ["inherit", "Projektstandard"],
        ["none", "Keine"],
        ["chapter", "Kapitel-Literatur (CSL)"],
      ],
      working.bibliography || "inherit",
    );
    const statusSel = mkSelect(
      [
        ["", "—"],
        ["entwurf", "Entwurf"],
        ["lektorat", "Lektorat"],
        ["fertig", "Fertig"],
      ],
      working.status || "",
    );

    const taxoCatInp = mkInput(working.filter_category, "z. B. autor, zutat, figur");
    const taxoTagInp = mkInput(working.filter_tag, "z. B. glossar");
    const taxoParentInp = mkInput(working.filter_parent, "Optionaler Unterbaum-Knoten");
    const taxoFieldsInp = mkInput((working.fields || []).join(", "), "z. B. saison, lagerung, ersatz");
    const taxoLayoutSel = mkSelect(
      [
        ["glossar", "Glossar"],
        ["autoren", "Autoren (mit Porträt)"],
        ["karten", "Karten (Warenkunde)"],
        ["bestimmung", "Bestimmungsbuch (Stammbaum)"],
        ["liste", "Kompakte Liste"],
      ],
      working.layout || "glossar",
    );
    const taxoSortSel = mkSelect(
      [
        ["alpha", "Alphabetisch (deutsch)"],
        ["tree", "Stammbaum (parent:)"],
        ["chrono", "Chronologisch (Datum)"],
      ],
      working.sort || "alpha",
    );
    const portraitChk = document.createElement("input");
    portraitChk.type = "checkbox";
    portraitChk.checked = Boolean(working.show_portrait);
    const portraitRow = document.createElement("label");
    portraitRow.className = "check-row";
    const portraitTxt = document.createElement("span");
    portraitTxt.textContent = "Porträtbild (<id>.portrait.jpg) anzeigen";
    portraitRow.append(portraitChk, portraitTxt);

    const resetChk = document.createElement("input");
    resetChk.type = "checkbox";
    resetChk.checked = Boolean(working.reset_page);
    const resetRow = document.createElement("label");
    resetRow.className = "check-row";
    const resetTxt = document.createElement("span");
    resetTxt.textContent = "Seitenzähler ab hier auf 1 setzen";
    resetRow.append(resetChk, resetTxt);

    const includeChk = document.createElement("input");
    includeChk.type = "checkbox";
    includeChk.checked = working.include_in_export !== false;
    const includeRow = document.createElement("label");
    includeRow.className = "check-row";
    const includeTxt = document.createElement("span");
    includeTxt.textContent = "Im PDF-Export berücksichtigen";
    includeRow.append(includeChk, includeTxt);

    const gridTop = document.createElement("div");
    gridTop.className = "bb-form-grid";
    if (!["schmutztitel", "titel", "pagebreak", "vakat"].includes(working.type)) {
      gridTop.append(mkField("Titel / Überschrift", titleInp));
    }
    if (["chapter", "impressum", "infobox"].includes(working.type)) {
      gridTop.append(mkField("Datei (relativ)", fileInp));
    }
    if (working.type === "register") {
      gridTop.append(mkField("Register-ID", idInp));
    }
    if (working.type === "taxo_verzeichnis") {
      gridTop.append(
        mkField("Layout", taxoLayoutSel),
        mkField("Sortierung", taxoSortSel),
        mkField("Filter: Kategorie", taxoCatInp),
        mkField("Filter: Tag", taxoTagInp),
        mkField("Filter: Unterbaum (parent)", taxoParentInp),
        mkField("Felder (Komma-Liste)", taxoFieldsInp),
      );
    }
    if (working.type === "chapter") {
      gridTop.append(
        mkField("Untertitel", subtitleInp),
        mkField("Rubrik (Section)", sectionInp),
        mkField("Kopfstil", hstyleSel),
        mkField("Literatur", bibSel),
        mkField("Status", statusSel),
      );
    }
    gridTop.append(
      mkField("Seitenumbruch davor", breakSel),
      mkField("Seitenzahlen", numSel),
      mkField("Ausrichtung", orientSel),
      mkField("Spalten", colsSel),
      mkField("Spaltenabstand", gutterInp),
    );
    formEl.append(gridTop, resetRow, includeRow);
    if (working.type === "taxo_verzeichnis") {
      formEl.append(portraitRow);
    }

    // Autorenliste für Kapitel/Beiträge
    let authors = working.authors.map((a) => ({ ...a }));
    const authorsWrap = document.createElement("div");
    authorsWrap.className = "bb-authors-wrap";
    if (working.type === "chapter") {
      const aHead = document.createElement("div");
      aHead.className = "section-label-row";
      const aLbl = document.createElement("span");
      aLbl.className = "section-label";
      aLbl.textContent = "Autoren (Sammelband / Jahrbuch)";
      const aAddBtn = document.createElement("button");
      aAddBtn.type = "button";
      aAddBtn.className = "sm-card-btn";
      aAddBtn.textContent = "+ Autor";
      aHead.append(aLbl, aAddBtn);

      const aList = document.createElement("div");
      aList.className = "bb-authors-list";

      const renderAuthors = () => {
        aList.innerHTML = "";
        if (authors.length === 0) {
          const hint = document.createElement("div");
          hint.className = "field-hint";
          hint.textContent = "Keine Beitragsautoren eingetragen.";
          aList.append(hint);
          return;
        }
        authors.forEach((a, i) => {
          const row = document.createElement("div");
          row.className = "bb-author-row";
          const nInp = mkInput(a.name, "Name (z. B. Dr. Anna Beispiel)");
          const oInp = mkInput(a.ort, "Ort(e)");
          const sInp = mkInput(a.sort, "Sortierschlüssel (optional)");
          nInp.addEventListener("input", () => (a.name = nInp.value));
          oInp.addEventListener("input", () => (a.ort = oInp.value));
          sInp.addEventListener("input", () => (a.sort = sInp.value));
          const del = document.createElement("button");
          del.type = "button";
          del.className = "chapter-mini-btn";
          del.textContent = "×";
          del.title = "Autor entfernen";
          del.addEventListener("click", () => {
            authors.splice(i, 1);
            renderAuthors();
          });
          row.append(nInp, oInp, sInp, del);
          aList.append(row);
        });
      };
      aAddBtn.addEventListener("click", () => {
        authors.push({ name: "", ort: "", sort: "" });
        renderAuthors();
      });
      renderAuthors();
      authorsWrap.append(aHead, aList);
      formEl.append(authorsWrap);
    }

    const cleanup = (result) => {
      backdrop.hidden = true;
      btnClose.removeEventListener("click", onCancel);
      btnCancel.removeEventListener("click", onCancel);
      btnSave.removeEventListener("click", onSave);
      document.removeEventListener("keydown", onKey);
      resolve(result);
    };

    const onCancel = () => cleanup(null);
    const onSave = () => {
      cleanup(
        sanitizeBlockForApi({
          ...working,
          title: titleInp.value.trim(),
          subtitle: subtitleInp.value.trim(),
          section: sectionInp.value.trim(),
          file: fileInp.value.trim() || null,
          id: working.type === "register" ? idInp.value.trim() || "stichwort" : working.id,
          break: breakSel.value,
          numbering: numSel.value,
          orientation: orientSel.value || null,
          header_style: working.type === "chapter" ? hstyleSel.value : working.header_style,
          bibliography: working.type === "chapter" ? bibSel.value : working.bibliography,
          status: working.type === "chapter" ? statusSel.value : working.status,
          reset_page: resetChk.checked,
          include_in_export: includeChk.checked,
          authors,
          filter_category: working.type === "taxo_verzeichnis" ? taxoCatInp.value.trim() : working.filter_category,
          filter_tag: working.type === "taxo_verzeichnis" ? taxoTagInp.value.trim() : working.filter_tag,
          filter_parent: working.type === "taxo_verzeichnis" ? taxoParentInp.value.trim() : working.filter_parent,
          layout: working.type === "taxo_verzeichnis" ? taxoLayoutSel.value : working.layout,
          fields:
            working.type === "taxo_verzeichnis"
              ? taxoFieldsInp.value.split(",").map((s) => s.trim()).filter(Boolean)
              : working.fields,
          show_portrait: working.type === "taxo_verzeichnis" ? portraitChk.checked : working.show_portrait,
          sort: working.type === "taxo_verzeichnis" ? taxoSortSel.value : working.sort,
          columns: colsSel.value ? parseInt(colsSel.value, 10) : null,
          column_gutter: gutterInp.value.trim() || null,
        }),
      );
    };
    const onKey = (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onCancel();
      }
    };

    btnClose.addEventListener("click", onCancel);
    btnCancel.addEventListener("click", onCancel);
    btnSave.addEventListener("click", onSave);
    document.addEventListener("keydown", onKey);
    backdrop.hidden = false;
    titleInp.focus();
  });
}

/**
 * Rendert die sortierbare `[[book]]`-Liste mit Drag & Drop, Export-Häkchen, Status & Wortzähler.
 */
export function renderBookBlueprintList(
  listEl,
  {
    book,
    activeFilePath,
    onOpenFile,
    onToggleInclude,
    onEditBlock,
    onMoveBlock,
    onRemoveBlock,
  },
) {
  listEl.innerHTML = "";
  let dragFrom = -1;

  (book || []).forEach((blk, idx) => {
    const meta = TYPE_MAP.get(blk.type) || { label: blk.type, icon: "•" };
    const li = document.createElement("li");
    li.className = "chapter-row bb-row";
    if (blk.include_in_export === false) li.classList.add("is-excluded");
    li.draggable = true;
    li.dataset.index = String(idx);

    li.addEventListener("dragstart", (e) => {
      dragFrom = idx;
      li.classList.add("is-dragging");
      e.dataTransfer?.setData("text/plain", String(idx));
    });
    li.addEventListener("dragend", () => {
      dragFrom = -1;
      li.classList.remove("is-dragging");
      listEl.querySelectorAll(".is-drag-over").forEach((el) => el.classList.remove("is-drag-over"));
    });
    li.addEventListener("dragover", (e) => {
      e.preventDefault();
      if (dragFrom !== -1 && dragFrom !== idx) li.classList.add("is-drag-over");
    });
    li.addEventListener("dragleave", () => li.classList.remove("is-drag-over"));
    li.addEventListener("drop", (e) => {
      e.preventDefault();
      li.classList.remove("is-drag-over");
      const from = dragFrom >= 0 ? dragFrom : parseInt(e.dataTransfer?.getData("text/plain") || "-1", 10);
      if (from >= 0 && from !== idx) onMoveBlock?.(from, idx);
    });

    const chk = document.createElement("input");
    chk.type = "checkbox";
    chk.className = "bb-export-chk";
    chk.checked = blk.include_in_export !== false;
    chk.title = "Im PDF-Export enthalten";
    chk.addEventListener("click", (e) => e.stopPropagation());
    chk.addEventListener("change", () => onToggleInclude?.(idx, chk.checked));

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "chapter-item bb-item";
    if (blk.abs_path && blk.abs_path === activeFilePath) {
      btn.classList.add("is-active");
    }

    const mainRow = document.createElement("span");
    mainRow.className = "bb-main-row";
    const iconSpan = document.createElement("span");
    iconSpan.className = "bb-type-icon";
    iconSpan.textContent = meta.icon;
    const titleSpan = document.createElement("span");
    titleSpan.className = "bb-title";
    titleSpan.textContent = blk.title || meta.label;
    mainRow.append(iconSpan, titleSpan);

    const subRow = document.createElement("span");
    subRow.className = "chapter-item-sub bb-meta-row";
    const parts = [];
    if (blk.type !== "chapter") parts.push(meta.label);
    if (blk.id) parts.push(`#${blk.id}`);
    const brk = BREAK_LABELS[blk.break];
    if (brk) parts.push(`↳ ${brk}`);
    if (blk.columns === 2) parts.push("2 Sp.");
    if (blk.reset_page) parts.push("S. 1");
    if (typeof blk.word_count === "number") parts.push(`${blk.word_count} W.`);
    if (Array.isArray(blk.authors) && blk.authors.length > 0) {
      parts.push(`${blk.authors.length} Aut.`);
    }
    subRow.textContent = parts.join(" · ");

    if (blk.status && STATUS_LABELS[blk.status]) {
      const badge = document.createElement("span");
      badge.className = `bb-status bb-status-${blk.status}`;
      badge.textContent = STATUS_LABELS[blk.status];
      mainRow.append(badge);
    }

    btn.append(mainRow, subRow);
    btn.addEventListener("click", () => {
      if (blk.abs_path) onOpenFile?.(blk.abs_path);
      else onEditBlock?.(idx);
    });

    const actions = document.createElement("div");
    actions.className = "chapter-row-actions";
    const mkBtn = (label, title, disabled, onClick) => {
      const ab = document.createElement("button");
      ab.type = "button";
      ab.className = "chapter-mini-btn";
      ab.textContent = label;
      ab.title = title;
      ab.disabled = disabled;
      ab.addEventListener("click", (e) => {
        e.stopPropagation();
        onClick();
      });
      return ab;
    };

    const moveRow = document.createElement("div");
    moveRow.style.display = "flex";
    moveRow.style.gap = "2px";
    moveRow.append(
      mkBtn("↑", "Nach oben", idx === 0, () => onMoveBlock?.(idx, idx - 1)),
      mkBtn("↓", "Nach unten", idx === book.length - 1, () => onMoveBlock?.(idx, idx + 1)),
    );
    const editRow = document.createElement("div");
    editRow.style.display = "flex";
    editRow.style.gap = "2px";
    editRow.append(
      mkBtn("✎", "Baustein bearbeiten", false, () => onEditBlock?.(idx)),
      mkBtn("×", "Aus Bauplan entfernen", false, () => onRemoveBlock?.(idx, blk.title || meta.label)),
    );
    actions.append(moveRow, editRow);

    li.append(chk, btn, actions);
    listEl.append(li);
  });
}
