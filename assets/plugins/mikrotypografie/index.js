const NNBSP = "\u202f";

const DEFAULT_OPTIONS = {
  narrowNbspAbbrev: true,
  narrowNbspUnits: true,
  ellipsis: true,
  collapseSpaces: true,
};

function transformProseSegment(segment, opts) {
  let text = segment;
  let changes = 0;

  const replaceCounted = (regex, replacement) => {
    const matches = text.match(regex);
    if (!matches) return;
    const next = text.replace(regex, replacement);
    if (next !== text) {
      changes += matches.length;
      text = next;
    }
  };

  if (opts.ellipsis) {
    replaceCounted(/\.{3}/g, "…");
  }

  if (opts.narrowNbspAbbrev) {
    // Typische mehrteilige deutsche Abkürzungen
    replaceCounted(/\b(i)\.[ \t]+(d)\.[ \t]+(R)\./g, `$1.${NNBSP}$2.${NNBSP}$3.`);
    replaceCounted(/\b(z)\.[ \t]+(B)\./g, `$1.${NNBSP}$2.`);
    replaceCounted(/\b(u)\.[ \t]+(a)\./g, `$1.${NNBSP}$2.`);
    replaceCounted(/\b(d)\.[ \t]+(h)\./g, `$1.${NNBSP}$2.`);
    replaceCounted(/\b(v)\.[ \t]+(a)\./g, `$1.${NNBSP}$2.`);
    replaceCounted(/\b(s)\.[ \t]+(o)\./g, `$1.${NNBSP}$2.`);
    replaceCounted(/\b(s)\.[ \t]+(u)\./g, `$1.${NNBSP}$2.`);
    replaceCounted(/\b(u)\.[ \t]+(Ä)\./g, `$1.${NNBSP}$2.`);
    replaceCounted(/\b(o)\.[ \t]+(Ä)\./g, `$1.${NNBSP}$2.`);
    // Vor Ziffern
    replaceCounted(/\b(S|Nr|Abs|Bd|Jg|vgl)\.[ \t]+(\d)/g, `$1.${NNBSP}$2`);
    replaceCounted(/(§)[ \t]+(\d)/g, `$1${NNBSP}$2`);
  }

  if (opts.narrowNbspUnits) {
    replaceCounted(
      /(\d)[ \t]+(mm|cm|km|mg|kg|ml|pt|px|em|min|°C|%|€|m|g|l|h|s)(?![A-Za-zÄÖÜäöüß])/g,
      `$1${NNBSP}$2`,
    );
  }

  if (opts.collapseSpaces) {
    // Mehrfachleerzeichen innerhalb einer Zeile (führende Einrückung bleibt erhalten)
    text = text
      .split("\n")
      .map((line) => {
        const match = line.match(/^([ \t]*)(.*)$/);
        const indent = match[1];
        const rest = match[2].replace(/ {2,}/g, (m) => {
          changes += 1;
          return " ";
        });
        return indent + rest;
      })
      .join("\n");
  }

  return { text, changes };
}

/**
 * Wendet deutsche Mikrotypografie-Regeln auf Prosa an.
 * Eingezäunte Codeblöcke (```...```) und Inline-Raw-Spans (`...`) bleiben unberührt.
 */
export function applyMikrotypografie(input, userOptions = {}) {
  const opts = { ...DEFAULT_OPTIONS, ...userOptions };
  const tokenRegex = /(```[\s\S]*?```|`[^`\n]*`)/g;

  let out = "";
  let totalChanges = 0;
  let lastIndex = 0;
  let match;

  while ((match = tokenRegex.exec(input)) !== null) {
    if (match.index > lastIndex) {
      const res = transformProseSegment(input.slice(lastIndex, match.index), opts);
      out += res.text;
      totalChanges += res.changes;
    }
    out += match[0];
    lastIndex = match.index + match[0].length;
  }

  if (lastIndex < input.length) {
    const res = transformProseSegment(input.slice(lastIndex), opts);
    out += res.text;
    totalChanges += res.changes;
  }

  return { text: out, changes: totalChanges };
}

export async function register(ctx) {
  let stored = {};
  try {
    stored = (await ctx.config.read()) || {};
  } catch {
    stored = {};
  }
  const options = { ...DEFAULT_OPTIONS, ...stored };

  ctx.commands.register({
    id: "mikrotypografie.applyDocument",
    title: "Mikrotypografie auf Dokument anwenden",
    shortcut: "Mod-Shift-M",
    run() {
      const before = ctx.editor.getText();
      const { text, changes } = applyMikrotypografie(before, options);
      if (changes > 0) {
        ctx.editor.setText(text);
        ctx.notify(`Mikrotypografie: ${changes} Stelle(n) korrigiert.`);
      } else {
        ctx.notify("Mikrotypografie: Nichts zu korrigieren.");
      }
    },
  });

  ctx.commands.register({
    id: "mikrotypografie.applySelection",
    title: "Mikrotypografie auf Auswahl anwenden",
    run() {
      const selected = ctx.editor.getSelection();
      if (!selected) {
        ctx.notify("Bitte zuerst Text markieren.");
        return;
      }
      const { text, changes } = applyMikrotypografie(selected, options);
      if (changes > 0) {
        ctx.editor.replaceSelection(text);
        ctx.notify(`Mikrotypografie (Auswahl): ${changes} Stelle(n) korrigiert.`);
      } else {
        ctx.notify("Mikrotypografie: Auswahl bereits sauber.");
      }
    },
  });

  return () => {};
}
