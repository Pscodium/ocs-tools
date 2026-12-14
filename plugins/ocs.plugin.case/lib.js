// Conversões do plugin "Maiúsculas e formatos". Puro: testado em lib.test.mjs.

/** Quebra em palavras: espaços, _, -, ., / e fronteiras camelCase (inclusive "HTTPServer"). */
export function words(text) {
  return text
    .replace(/([\p{Ll}\p{N}])(\p{Lu})/gu, "$1 $2")
    .replace(/(\p{Lu})(\p{Lu}\p{Ll})/gu, "$1 $2")
    .split(/[^\p{L}\p{N}]+/u)
    .filter(Boolean);
}

const lower = (w) => w.toLocaleLowerCase("pt-BR");
const upper = (w) => w.toLocaleUpperCase("pt-BR");
const cap = (w) => upper(w.charAt(0)) + lower(w.slice(1));
const stripAccents = (s) => s.normalize("NFD").replace(/\p{M}/gu, "");

/** Palavras curtas que ficam minúsculas no meio de um título. */
const SMALL = new Set(["a", "o", "as", "os", "e", "de", "da", "do", "das", "dos", "em", "na", "no", "nas", "nos", "um", "uma", "por", "para", "com", "of", "the", "and", "to", "in"]);

export const CASES = {
  camel: { label: "camelCase", fn: (t) => words(t).map((w, i) => (i ? cap(w) : lower(w))).join("") },
  pascal: { label: "PascalCase", fn: (t) => words(t).map(cap).join("") },
  snake: { label: "snake_case", fn: (t) => words(t).map(lower).join("_") },
  constant: { label: "CONSTANTE", fn: (t) => words(t).map(upper).join("_") },
  kebab: { label: "kebab-case", fn: (t) => words(t).map(lower).join("-") },
  dot: { label: "dot.case", fn: (t) => words(t).map(lower).join(".") },
  slug: { label: "slug", fn: (t) => lower(stripAccents(words(t).join("-"))).replace(/[^a-z0-9-]/g, "") },
  title: {
    label: "Título",
    fn: (t) => lineWise(t, (l) => l.replace(/[\p{L}\p{N}]+/gu, (w, i) => (i > 0 && SMALL.has(lower(w)) ? lower(w) : cap(w)))),
  },
  sentence: {
    label: "Frase",
    fn: (t) => lower(t).replace(/(^\s*|[.!?…]\s+)(\p{L})/gu, (_, p, c) => p + upper(c)),
  },
  upper: { label: "MAIÚSCULAS", fn: upper },
  lower: { label: "minúsculas", fn: lower },
  swap: {
    label: "iNVERTER",
    fn: (t) => [...t].map((c) => (c === upper(c) ? lower(c) : upper(c))).join(""),
  },
};

function lineWise(text, fn) {
  return text.split("\n").map(fn).join("\n");
}

/** Identificadores (camel, snake…) convertem cada linha separadamente. */
const PER_LINE = new Set(["camel", "pascal", "snake", "constant", "kebab", "dot", "slug"]);

export function convert(key, text) {
  const c = CASES[key];
  if (!c) throw new Error(`formato desconhecido: ${key}`);
  return PER_LINE.has(key) ? lineWise(text, c.fn) : c.fn(text);
}
