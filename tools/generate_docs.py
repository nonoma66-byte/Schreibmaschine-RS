#!/usr/bin/env python3
"""Generiert docs/CODE_REFERENZ.md für Schreibmaschine RS (reine Python-3-Standardbibliothek).

Erfasst:
- Workspace-Version (aus app/src-tauri/tauri.conf.json) & Plugin-API v3.0
- Rust-Crates (//! Modul-Kurzbeschreibungen, #[tauri::command]-Handler, pub-Typen/-Funktionen)
- Frontend ES-Module (JSDoc-Dateiköpfe & exportierte Funktionen/Konstanten)
- Eingebaute Assets (Presets, Themes, Plugins) & Prosa-Typst-Bausteine (_prosa_scope)
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_FILE = ROOT / "docs" / "CODE_REFERENZ.md"

TAURI_CONF = ROOT / "app" / "src-tauri" / "tauri.conf.json"
UNIVERSAL_TYP = ROOT / "assets" / "templates" / "universal.typ"


def read_utf8(path: Path) -> str:
    return path.read_text(encoding="utf-8", errors="replace").lstrip("\ufeff")


def read_app_version() -> str:
    data = json.loads(read_utf8(TAURI_CONF))
    return str(data.get("version", "0.0.0"))


def extract_toml_field(text: str, key: str) -> str:
    m = re.search(rf'^\s*{re.escape(key)}\s*=\s*"([^"]*)"', text, flags=re.MULTILINE)
    return m.group(1) if m else ""


def extract_rust_doc_summary(text: str) -> str:
    lines: list[str] = []
    for raw in text.splitlines():
        s = raw.strip()
        if s.startswith("//!"):
            lines.append(s[3:].strip())
        elif s == "" and lines:
            break
        elif not s.startswith("//") and lines:
            break
        elif s and not s.startswith("//!"):
            break
    joined = " ".join(part for part in lines if part)
    return joined[:180] + ("…" if len(joined) > 180 else "")


def extract_tauri_commands(text: str) -> list[str]:
    cmds: list[str] = []
    lines = text.splitlines()
    for i, line in enumerate(lines):
        if "#[tauri::command]" not in line:
            continue
        for j in range(i + 1, min(len(lines), i + 6)):
            m = re.match(r"^\s*pub\s+(?:async\s+)?fn\s+([a-zA-Z0-9_]+)\s*\(", lines[j])
            if m:
                cmds.append(m.group(1))
                break
    return cmds


def extract_rust_pubs(text: str) -> tuple[list[str], list[str]]:
    types: list[str] = []
    fns: list[str] = []
    for line in text.splitlines():
        mt = re.match(r"^\s*pub\s+(struct|enum|trait)\s+([A-Za-z0-9_]+)", line)
        if mt:
            types.append(f"{mt.group(1)} `{mt.group(2)}`")
            continue
        mf = re.match(r"^\s*pub\s+(?:async\s+)?fn\s+([A-Za-z0-9_]+)\s*(?:<[^>]*>)?\(", line)
        if mf:
            fns.append(mf.group(1))
    return types, fns


def extract_js_summary(text: str) -> str:
    m = re.search(r"/\*\*([\s\S]*?)\*/", text[:1200])
    if m:
        body = " ".join(
            ln.strip().lstrip("*").strip()
            for ln in m.group(1).splitlines()
            if ln.strip().lstrip("*").strip()
        )
        return body[:160] + ("…" if len(body) > 160 else "")
    for line in text.splitlines()[:5]:
        s = line.strip()
        if s.startswith("//"):
            return s[2:].strip()[:160]
    return ""


def extract_js_exports(text: str) -> list[str]:
    exports: list[str] = []
    for line in text.splitlines():
        m = re.match(r"^\s*export\s+(?:async\s+)?(?:function|const|class)\s+([A-Za-z0-9_]+)", line)
        if m:
            exports.append(m.group(1))
    return exports


def extract_prosa_scope(path: Path) -> list[str]:
    if not path.is_file():
        return []
    text = read_utf8(path)
    m = re.search(r"#let\s+_prosa_scope\s*=\s*\(([\s\S]*?)\n\)", text)
    if not m:
        return []
    names: list[str] = []
    for line in m.group(1).splitlines():
        mk = re.match(r'^\s*(?:"([^"]+)"|([A-Za-z0-9_-]+))\s*:', line)
        if mk:
            name = mk.group(1) or mk.group(2)
            if not name.startswith("_sm_"):
                names.append(f"#{name}")
    return names


def format_list_compact(items: list[str], limit: int = 12) -> str:
    if not items:
        return "—"
    shown = items[:limit]
    tail = f" *(+{len(items) - limit} weitere)*" if len(items) > limit else ""
    return ", ".join(shown) + tail


def generate() -> str:
    version = read_app_version()
    out: list[str] = [
        f"# Code-Referenz — Schreibmaschine RS `v{version}`",
        "",
        "> Automatisch erzeugt durch `python tools/generate_docs.py` (reine Standardbibliothek).",
        f"> **Plugin-API:** `v3.0` · **Typst-API-Docs (Rust):** `cargo doc --workspace --no-deps`",
        "",
        "---",
        "",
        "## 1. Rust-Workspace & Crates",
        "",
    ]

    crate_dirs = sorted(
        [p for p in (ROOT / "crates").iterdir() if p.is_dir() and (p / "src").is_dir()]
    )
    crate_dirs.append(ROOT / "app" / "src-tauri")

    all_commands: list[tuple[str, str]] = []
    for cdir in crate_dirs:
        label = cdir.relative_to(ROOT).as_posix()
        out.append(f"### `{label}`")
        out.append("")
        rs_files = sorted((cdir / "src").rglob("*.rs"))
        for rs in rs_files:
            rel = rs.relative_to(cdir / "src").as_posix()
            text = read_utf8(rs)
            summary = extract_rust_doc_summary(text)
            cmds = extract_tauri_commands(text)
            for c in cmds:
                all_commands.append((c, f"{label}/src/{rel}"))
            types, fns = extract_rust_pubs(text)
            meta_parts: list[str] = []
            if summary:
                meta_parts.append(summary)
            if types:
                meta_parts.append("Typen: " + format_list_compact(types, 8))
            if fns and not cmds:
                meta_parts.append(
                    "Funktionen: " + format_list_compact([f"`{fn}`" for fn in fns], 10)
                )
            elif cmds:
                meta_parts.append(f"`#[tauri::command]`: {len(cmds)}")
            desc = " — ".join(meta_parts) if meta_parts else "—"
            out.append(f"- **`src/{rel}`**: {desc}")
        out.append("")

    out.extend(
        [
            "---",
            "",
            f"## 2. Tauri-IPC-Commands ({len(all_commands)})",
            "",
            "| Command | Quelldatei |",
            "| :--- | :--- |",
        ]
    )
    for cmd_name, src_path in sorted(all_commands, key=lambda x: x[0]):
        out.append(f"| `{cmd_name}` | `{src_path}` |")

    out.extend(
        [
            "",
            "---",
            "",
            "## 3. Frontend-Module (`app/ui/src/`)",
            "",
        ]
    )
    js_files = sorted((ROOT / "app" / "ui" / "src").rglob("*.js"))
    for js in js_files:
        rel = js.relative_to(ROOT / "app" / "ui" / "src").as_posix()
        text = read_utf8(js)
        summary = extract_js_summary(text)
        exports = extract_js_exports(text)
        parts: list[str] = []
        if summary:
            parts.append(summary)
        if exports:
            parts.append("Exporte: " + format_list_compact([f"`{e}`" for e in exports], 10))
        out.append(f"- **`{rel}`**: {' — '.join(parts) if parts else '—'}")

    out.extend(["", "---", "", "## 4. Prosa-Typst-Bausteine (`assets/templates/universal.typ`)", ""])
    macros = extract_prosa_scope(UNIVERSAL_TYP)
    out.append(
        "Exportierte Makros im `_prosa_scope`: "
        + (", ".join(f"`{m}`" for m in macros) if macros else "—")
    )

    out.extend(["", "---", "", "## 5. Eingebaute Presets, Themes & Plugins", ""])

    presets = sorted((ROOT / "assets" / "presets").glob("*.toml"))
    out.append(f"### Presets (`assets/presets/`, {len(presets)})")
    out.append("")
    for p in presets:
        txt = read_utf8(p)
        name = extract_toml_field(txt, "name") or p.stem
        out.append(f"- **`{p.name}`** — {name}")
    out.append("")

    themes = sorted((ROOT / "assets" / "themes").glob("*/theme.toml"))
    out.append(f"### Themes (`assets/themes/`, {len(themes)})")
    out.append("")
    for t in themes:
        txt = read_utf8(t)
        tid = extract_toml_field(txt, "id") or t.parent.name
        name = extract_toml_field(txt, "name") or tid
        mode = extract_toml_field(txt, "mode") or "light"
        out.append(f"- **`{tid}`** — {name} (`{mode}`)")
    out.append("")

    plugins = sorted((ROOT / "assets" / "plugins").glob("*/plugin.toml"))
    out.append(f"### Built-in-Plugins (`assets/plugins/`, {len(plugins)})")
    out.append("")
    for pl in plugins:
        txt = read_utf8(pl)
        pid = extract_toml_field(txt, "id") or pl.parent.name
        name = extract_toml_field(txt, "name") or pid
        ver = extract_toml_field(txt, "version") or "—"
        out.append(f"- **`{pid}`** — {name} (`v{ver}`)")
    out.append("")

    return "\n".join(out)


def main() -> int:
    OUT_FILE.parent.mkdir(parents=True, exist_ok=True)
    content = generate()
    OUT_FILE.write_text(content, encoding="utf-8", newline="\n")
    print(f"OK: {OUT_FILE.relative_to(ROOT).as_posix()} ({len(content.splitlines())} Zeilen)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
