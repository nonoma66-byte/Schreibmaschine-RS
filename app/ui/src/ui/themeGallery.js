/**
 * Rendert die visuelle 2-Spalten-Themengalerie mit optionalem `preview.png`
 * oder automatischer Live-Miniaturkarte aus den Farben von `[preview]` in `theme.toml`.
 */
export function renderThemeGallery(container, { themes = [], activeThemeId, onSelect }) {
  if (!container) return;
  container.innerHTML = "";

  for (const theme of themes) {
    const isActive = theme.id === activeThemeId;
    const isDark = theme.mode === "dark";
    const p = theme.preview || {};
    const deskColor = p.desk_color || (isDark ? "#111317" : "#2f2b27");
    const paperColor = p.paper_color || (isDark ? "#1c1f26" : "#fbf8f1");
    const accentColor = p.accent_color || (isDark ? "#c99b5c" : "#8a5a2b");
    const textColor = p.text_color || (isDark ? "#ddd8ce" : "#23201c");

    const card = document.createElement("button");
    card.type = "button";
    card.className = "sm-theme-card";
    card.classList.toggle("is-active", isActive);
    card.setAttribute("aria-pressed", String(isActive));
    card.title = theme.description || theme.name;
    card.dataset.themeId = theme.id;

    const thumb = document.createElement("div");
    thumb.className = "sm-theme-thumb";
    thumb.style.background = deskColor;

    if (theme.preview_image_url) {
      const img = document.createElement("img");
      img.src = theme.preview_image_url;
      img.alt = theme.name;
      img.className = "sm-theme-thumb-img";
      img.loading = "lazy";
      thumb.appendChild(img);
    } else {
      const sheet = document.createElement("div");
      sheet.className = "sm-theme-mini-sheet";
      sheet.style.background = paperColor;
      sheet.style.color = textColor;

      const glyph = document.createElement("span");
      glyph.className = "sm-theme-mini-aa";
      glyph.textContent = "Aa";

      const line1 = document.createElement("span");
      line1.className = "sm-theme-mini-line";
      line1.style.background = textColor;

      const line2 = document.createElement("span");
      line2.className = "sm-theme-mini-line is-short";
      line2.style.background = textColor;

      sheet.append(glyph, line1, line2);

      const bar = document.createElement("span");
      bar.className = "sm-theme-mini-accent";
      bar.style.background = accentColor;

      thumb.append(sheet, bar);
    }

    const meta = document.createElement("div");
    meta.className = "sm-theme-meta";

    const title = document.createElement("span");
    title.className = "sm-theme-name";
    title.textContent = theme.source === "user" ? `${theme.name} ★` : theme.name;
    meta.appendChild(title);

    const tags = Array.isArray(theme.tags) ? theme.tags.slice(0, 3) : [];
    if (tags.length > 0) {
      const tagRow = document.createElement("div");
      tagRow.className = "sm-theme-tags";
      for (const tag of tags) {
        const chip = document.createElement("span");
        chip.className = "sm-theme-tag";
        chip.textContent = tag;
        tagRow.appendChild(chip);
      }
      meta.appendChild(tagRow);
    }

    card.append(thumb, meta);
    card.addEventListener("click", () => {
      onSelect?.(theme.id);
    });
    container.appendChild(card);
  }
}
