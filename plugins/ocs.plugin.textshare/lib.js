// Regras do plugin "Texto para o celular". Puro: testado em lib.test.mjs.

/** Máximo que cabe num QR (versão 40, nível L, modo byte). */
export const MAX_BYTES = 2953;
/** Acima disso o QR fica denso demais para a câmera ler com facilidade. */
export const COMFORT_BYTES = 800;

export const bytes = (text) => new TextEncoder().encode(text).length;

/** "url" (o celular oferece abrir), "wifi", "text". */
export function kind(text) {
  const t = text.trim();
  if (/^https?:\/\/\S+$/i.test(t)) return "url";
  if (/^WIFI:/i.test(t)) return "wifi";
  return "text";
}

/** Situação do tamanho: "empty" | "ok" | "dense" | "too-big". */
export function size(text) {
  const n = bytes(text);
  if (!text.trim()) return "empty";
  if (n > MAX_BYTES) return "too-big";
  return n > COMFORT_BYTES ? "dense" : "ok";
}

const esc = (s) => s.replace(/([\;,:"])/g, "\\$1");

/** Conteúdo de QR de Wi-Fi (o celular conecta direto). */
export function wifi(ssid, password, hidden = false) {
  const auth = password ? "WPA" : "nopass";
  return `WIFI:T:${auth};S:${esc(ssid)};${password ? `P:${esc(password)};` : ""}${hidden ? "H:true;" : ""};`;
}
