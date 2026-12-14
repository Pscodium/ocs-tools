// Contagens do plugin "Contar texto". Puro: testado em lib.test.mjs.

const segmenter =
  typeof Intl.Segmenter === "function" ? new Intl.Segmenter("pt-BR", { granularity: "grapheme" }) : null;

/** Caracteres como o usuário vê (emoji com modificador = 1). */
export function graphemes(text) {
  if (!segmenter) return [...text].length;
  let n = 0;
  for (const _ of segmenter.segment(text)) n++;
  return n;
}

const WORD = /[\p{L}\p{N}]+(?:['’-][\p{L}\p{N}]+)*/gu;

/** Leitura ~200 palavras/min, fala ~130 (português). */
export const WPM = { read: 200, speak: 130 };

export function stats(text) {
  const words = text.match(WORD)?.length ?? 0;
  const trimmed = text.trim();
  return {
    chars: graphemes(text),
    charsNoSpaces: graphemes(text.replace(/\s+/g, "")),
    words,
    lines: text ? text.split(/\r\n|\r|\n/).length : 0,
    paragraphs: trimmed ? trimmed.split(/(?:\r?\n\s*){2,}/).length : 0,
    sentences: trimmed ? (trimmed.match(/[^.!?…]+(?:[.!?…]+|$)/g) ?? []).filter((s) => /[\p{L}\p{N}]/u.test(s)).length : 0,
    bytes: new TextEncoder().encode(text).length,
    readSeconds: Math.round((words / WPM.read) * 60),
    speakSeconds: Math.round((words / WPM.speak) * 60),
  };
}

/** 0 → "0 s", 75 → "1 min 15 s", 3600 → "1 h". */
export function duration(seconds) {
  if (seconds < 60) return `${seconds} s`;
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  return [h && `${h} h`, m && `${m} min`, s && !h && `${s} s`].filter(Boolean).join(" ");
}

/** Palavras mais frequentes (≥ 3 letras), para revisar repetição. */
export function topWords(text, limit = 5) {
  const counts = new Map();
  for (const w of text.toLowerCase().match(WORD) ?? []) {
    if ([...w].length < 3) continue;
    counts.set(w, (counts.get(w) ?? 0) + 1);
  }
  return [...counts]
    .filter(([, n]) => n > 1)
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
    .slice(0, limit);
}
