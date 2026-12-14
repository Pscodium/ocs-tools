// Decodificação de JWT. Puro: testado em lib.test.mjs. Não verifica assinatura
// (precisaria da chave); só lê o que o token diz.

function b64url(part) {
  const b64 = part.replace(/-/g, "+").replace(/_/g, "/");
  const padded = b64 + "=".repeat((4 - (b64.length % 4)) % 4);
  if (!/^[A-Za-z0-9+/]*=*$/.test(padded)) throw new Error("base64url inválido");
  const bin = atob(padded);
  return new TextDecoder("utf-8", { fatal: true }).decode(Uint8Array.from(bin, (c) => c.charCodeAt(0)));
}

function json(part, what) {
  try {
    return JSON.parse(b64url(part));
  } catch {
    throw new Error(`${what} não é JSON em base64url`);
  }
}

/** Aceita "Bearer x.y.z", aspas e espaços em volta. */
export function clean(text) {
  return text.trim().replace(/^["']|["']$/g, "").replace(/^Bearer\s+/i, "").trim();
}

export function decode(text) {
  const token = clean(text);
  if (!token) throw new Error("cole um JWT");
  const parts = token.split(".");
  if (parts.length === 5) throw new Error("é um JWE (criptografado): o conteúdo não dá para ler sem a chave");
  if (parts.length !== 3) throw new Error(`um JWT tem 3 partes separadas por ponto; este tem ${parts.length}`);
  const header = json(parts[0], "o header");
  const payload = json(parts[1], "o payload");
  return { header, payload, signature: parts[2], alg: header.alg ?? "?" };
}

const DATE_CLAIMS = { exp: "Expira", iat: "Emitido", nbf: "Válido a partir de", auth_time: "Autenticado" };

/** "há 3 h", "em 2 dias". */
export function relative(seconds, nowSeconds) {
  const d = seconds - nowSeconds;
  const abs = Math.abs(d);
  const [n, unit] =
    abs < 60 ? [abs, "s"] : abs < 3600 ? [Math.floor(abs / 60), "min"] : abs < 86400 ? [Math.floor(abs / 3600), "h"] : [Math.floor(abs / 86400), abs < 172800 ? "dia" : "dias"];
  return d >= 0 ? `em ${n} ${unit}` : `há ${n} ${unit}`;
}

function fmt(seconds) {
  return new Date(seconds * 1000).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "medium" });
}

/** Datas legíveis das claims numéricas conhecidas. */
export function dates(payload, nowSeconds) {
  return Object.entries(DATE_CLAIMS)
    .filter(([k]) => typeof payload[k] === "number")
    .map(([k, label]) => ({ claim: k, label, when: fmt(payload[k]), relative: relative(payload[k], nowSeconds) }));
}

/** "valid" | "expired" | "not-yet" | "no-exp". */
export function status(payload, nowSeconds) {
  if (typeof payload.nbf === "number" && nowSeconds < payload.nbf) return "not-yet";
  if (typeof payload.exp !== "number") return "no-exp";
  return nowSeconds >= payload.exp ? "expired" : "valid";
}
