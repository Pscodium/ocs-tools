// Codificações de texto, ida e volta. Puro: testado com node --test.

function utf8(text) {
  return new TextEncoder().encode(text);
}

function fromUtf8(bytes) {
  return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
}

function toBase64(bytes) {
  let bin = "";
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin);
}

function fromBase64(text) {
  const clean = text.replace(/\s+/g, "").replace(/-/g, "+").replace(/_/g, "/");
  const padded = clean + "=".repeat((4 - (clean.length % 4)) % 4);
  const bin = atob(padded);
  return Uint8Array.from(bin, (c) => c.charCodeAt(0));
}

const ENTITIES = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };
const NAMED = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " " };

/** `encode`/`decode` de cada formato. `decode` lança erro com mensagem clara. */
export const CODECS = {
  base64: {
    label: "Base64",
    encode: (t) => toBase64(utf8(t)),
    decode: (t) => fromUtf8(fromBase64(t)),
  },
  base64url: {
    label: "Base64 URL",
    encode: (t) => toBase64(utf8(t)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, ""),
    decode: (t) => fromUtf8(fromBase64(t)),
  },
  url: {
    label: "URL",
    encode: (t) => encodeURIComponent(t),
    decode: (t) => decodeURIComponent(t.replace(/\+/g, " ")),
  },
  html: {
    label: "HTML",
    encode: (t) => t.replace(/[&<>"']/g, (c) => ENTITIES[c]),
    decode: (t) =>
      t.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (m, e) => {
        if (e[0] === "#") {
          const code = e[1].toLowerCase() === "x" ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10);
          return Number.isFinite(code) ? String.fromCodePoint(code) : m;
        }
        return NAMED[e.toLowerCase()] ?? m;
      }),
  },
  hex: {
    label: "Hex",
    encode: (t) => Array.from(utf8(t), (b) => b.toString(16).padStart(2, "0")).join(" "),
    decode: (t) => {
      const clean = t.replace(/0x/gi, "").replace(/[\s,:]/g, "");
      if (!/^[0-9a-f]*$/i.test(clean) || clean.length % 2) throw new Error("hex inválido");
      return fromUtf8(Uint8Array.from(clean.match(/../g) ?? [], (h) => parseInt(h, 16)));
    },
  },
  unicode: {
    label: "\\u escape",
    encode: (t) =>
      Array.from(t, (c) => {
        const cp = c.codePointAt(0);
        if (cp >= 0x20 && cp < 0x7f) return c;
        return cp > 0xffff
          ? c
              .split("")
              .map((u) => "\\u" + u.charCodeAt(0).toString(16).padStart(4, "0"))
              .join("")
          : "\\u" + cp.toString(16).padStart(4, "0");
      }).join(""),
    decode: (t) =>
      t
        .replace(/\\u\{([0-9a-f]+)\}/gi, (_, h) => String.fromCodePoint(parseInt(h, 16)))
        .replace(/\\u([0-9a-f]{4})/gi, (_, h) => String.fromCharCode(parseInt(h, 16))),
  },
};

/** Converte e devolve `{ ok, text }` ou `{ ok: false, error }`. */
export function convert(codec, direction, text) {
  const c = CODECS[codec];
  if (!c) return { ok: false, error: "formato desconhecido" };
  try {
    return { ok: true, text: c[direction](text) };
  } catch (e) {
    const what = direction === "decode" ? `não é ${c.label} válido` : "não foi possível codificar";
    return { ok: false, error: `${what}${e?.message ? ` (${e.message})` : ""}` };
  }
}

/** Palpite de formato para texto colado (para decodificar). */
export function guess(text) {
  const t = text.trim();
  if (!t) return null;
  if (/&(#\d+|#x[0-9a-f]+|[a-z]+);/i.test(t)) return "html";
  if (/\\u[0-9a-f]{4}/i.test(t)) return "unicode";
  if (/%[0-9a-f]{2}/i.test(t)) return "url";
  if (/^([0-9a-f]{2}[\s:]?)+$/i.test(t) && t.replace(/\s/g, "").length >= 4) return "hex";
  if (/^[A-Za-z0-9_-]+$/.test(t) && t.length >= 8 && /[-_]/.test(t)) return "base64url";
  if (/^[A-Za-z0-9+/]+={0,2}$/.test(t) && t.length % 4 === 0 && t.length >= 8) return "base64";
  return null;
}
