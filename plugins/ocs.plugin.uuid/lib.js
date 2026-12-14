// Geradores de ids. Puro (só `crypto.getRandomValues`): testado com node --test.

const HEX = Array.from({ length: 256 }, (_, i) => i.toString(16).padStart(2, "0"));
const CROCKFORD = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const NANO = "useandom-26T198340PX75pxJACKVERYMINDBUSHWOLF_GQZbfghjklqvwyzrict";

function random(n) {
  return crypto.getRandomValues(new Uint8Array(n));
}

function format(b) {
  const h = Array.from(b, (x) => HEX[x]).join("");
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}

/** UUID v4 (aleatório). */
export function uuidv4() {
  const b = random(16);
  b[6] = (b[6] & 0x0f) | 0x40;
  b[8] = (b[8] & 0x3f) | 0x80;
  return format(b);
}

/** UUID v7 (RFC 9562): 48 bits de milissegundos + aleatório; ordena por tempo. */
export function uuidv7(now = Date.now()) {
  const b = random(16);
  let t = now;
  for (let i = 5; i >= 0; i--) {
    b[i] = t % 256;
    t = Math.floor(t / 256);
  }
  b[6] = (b[6] & 0x0f) | 0x70;
  b[8] = (b[8] & 0x3f) | 0x80;
  return format(b);
}

/** ULID: 10 caracteres de tempo + 16 aleatórios, base32 de Crockford. */
export function ulid(now = Date.now()) {
  let t = now;
  let time = "";
  for (let i = 0; i < 10; i++) {
    time = CROCKFORD[t % 32] + time;
    t = Math.floor(t / 32);
  }
  const r = random(16);
  let rand = "";
  for (let i = 0; i < 16; i++) rand += CROCKFORD[r[i] & 31];
  return time + rand;
}

/** nanoid (21 caracteres, URL-safe). */
export function nanoid(size = 21) {
  return Array.from(random(size), (x) => NANO[x & 63]).join("");
}

export const KINDS = {
  v4: { label: "UUID v4", make: uuidv4 },
  v7: { label: "UUID v7 (ordenável)", make: uuidv7 },
  ulid: { label: "ULID", make: ulid },
  nanoid: { label: "nanoid", make: nanoid },
};

/** Aplica as opções de saída (só UUIDs têm hífens e caixa). */
export function generate(kind, { upper = false, hyphens = true } = {}) {
  let id = (KINDS[kind] ?? KINDS.v4).make();
  if (kind === "v4" || kind === "v7") {
    if (!hyphens) id = id.replaceAll("-", "");
    if (upper) id = id.toUpperCase();
  }
  return id;
}
