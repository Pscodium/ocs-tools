// Conversões de data e hora (puras, testadas com node --test).

const UNITS = {
  ms: 1,
  s: 1000, seg: 1000, segundo: 1000, segundos: 1000, sec: 1000,
  m: 60e3, min: 60e3, minuto: 60e3, minutos: 60e3,
  h: 3600e3, hr: 3600e3, hora: 3600e3, horas: 3600e3,
  d: 86400e3, dia: 86400e3, dias: 86400e3, day: 86400e3, days: 86400e3,
  w: 604800e3, sem: 604800e3, semana: 604800e3, semanas: 604800e3,
};
const CALENDAR = { mes: "month", mês: "month", meses: "month", mo: "month", a: "year", ano: "year", anos: "year", y: "year" };

function addCalendar(date, unit, n) {
  const d = new Date(date);
  if (unit === "month") d.setMonth(d.getMonth() + n);
  else d.setFullYear(d.getFullYear() + n);
  return d.getTime();
}

/** Número puro: até 11 dígitos = segundos; 12–13 = milissegundos; 16 = microssegundos. */
function fromNumber(text) {
  const t = text.trim();
  if (!/^-?\d+(\.\d+)?$/.test(t)) return null;
  const digits = t.replace(/^-/, "").split(".")[0].length;
  const n = Number(t);
  if (digits <= 11) return { ms: Math.round(n * 1000), unit: "segundos" };
  if (digits <= 14) return { ms: Math.round(n), unit: "milissegundos" };
  return { ms: Math.round(n / 1000), unit: "microssegundos" };
}

/** Data absoluta: ISO, `AAAA-MM-DD HH:mm`, `DD/MM/AAAA [HH:mm[:ss]]`, ou número. */
function absolute(text, now) {
  const t = text.trim().toLowerCase();
  if (!t || t === "agora" || t === "now") return { ms: now };
  if (t === "hoje" || t === "today") return { ms: new Date(now).setHours(0, 0, 0, 0) };
  if (t === "amanhã" || t === "amanha" || t === "tomorrow") return { ms: new Date(now).setHours(24, 0, 0, 0) };
  if (t === "ontem" || t === "yesterday") return { ms: new Date(now).setHours(-24, 0, 0, 0) };
  const num = fromNumber(t);
  if (num) return num;
  const br = t.match(/^(\d{1,2})\/(\d{1,2})\/(\d{4})(?:[ ,t]+(\d{1,2}):(\d{2})(?::(\d{2}))?)?$/);
  if (br) {
    const [, d, mo, y, h = 0, mi = 0, s = 0] = br.map((x) => (x === undefined ? undefined : Number(x)));
    return { ms: new Date(y, mo - 1, d, h, mi, s).getTime() };
  }
  // `2026-12-13 10:00` → ISO local; com Z/offset o Date entende o fuso.
  const iso = text.trim().replace(/^(\d{4}-\d{2}-\d{2}) (\d)/, "$1T$2");
  if (/^\d{4}-\d{2}-\d{2}/.test(iso)) {
    const ms = Date.parse(/T/.test(iso) || iso.length > 10 ? iso : `${iso}T00:00`);
    if (Number.isFinite(ms)) return { ms };
  }
  return null;
}

/**
 * Interpreta a entrada: data absoluta seguida de deslocamentos opcionais
 * (`agora + 3h`, `+90min`, `13/12/2026 - 2 dias`, `1700000000 + 1d`).
 * Devolve `{ ms, unit? }` ou `{ error }`.
 */
export function parseInput(input, now = Date.now()) {
  const text = input.trim();
  const re = /\s*([+-])\s*(\d+(?:[.,]\d+)?)\s*([a-zçãê]+)\s*$/i;
  const shifts = [];
  let rest = text;
  for (let m = rest.match(re); m; m = rest.match(re)) {
    shifts.unshift(m);
    rest = rest.slice(0, m.index);
  }
  const base = absolute(rest, now);
  if (!base) return { error: "não entendi a data. Exemplos: 1734100000, 2026-12-13 10:00, 13/12/2026, agora + 3h" };
  let ms = base.ms;
  for (const [, sign, amount, rawUnit] of shifts) {
    const unit = rawUnit.toLowerCase();
    const n = Number(amount.replace(",", ".")) * (sign === "-" ? -1 : 1);
    if (UNITS[unit]) ms += n * UNITS[unit];
    else if (CALENDAR[unit]) ms = addCalendar(ms, CALENDAR[unit], Math.trunc(n));
    else return { error: `unidade desconhecida: ${rawUnit} (use s, min, h, d, sem, mês, ano)` };
  }
  return Number.isFinite(ms) && Math.abs(ms) < 8.64e15 ? { ms: Math.round(ms), unit: base.unit } : { error: "data fora do intervalo" };
}

/** "há 3 horas" / "em 2 dias" (unidade maior que cabe). */
export function relative(ms, now = Date.now(), locale = "pt-BR") {
  const diff = (ms - now) / 1000;
  const steps = [
    ["year", 31536000],
    ["month", 2592000],
    ["week", 604800],
    ["day", 86400],
    ["hour", 3600],
    ["minute", 60],
    ["second", 1],
  ];
  const fmt = new Intl.RelativeTimeFormat(locale, { numeric: "auto" });
  for (const [unit, secs] of steps) {
    if (Math.abs(diff) >= secs || unit === "second") return fmt.format(Math.round(diff / secs), unit);
  }
  return "";
}

/** Data e hora num fuso, com o deslocamento: `13/12/2026, 10:00:00 (UTC−03:00)`. */
export function inZone(ms, timeZone, locale = "pt-BR") {
  const d = new Date(ms);
  const date = new Intl.DateTimeFormat(locale, { timeZone, dateStyle: "short", timeStyle: "medium" }).format(d);
  const offset = new Intl.DateTimeFormat("en-US", { timeZone, timeZoneName: "longOffset" })
    .formatToParts(d)
    .find((p) => p.type === "timeZoneName")?.value.replace("GMT", "UTC") || "UTC";
  return `${date} (${offset === "UTC" ? "UTC+00:00" : offset})`;
}

/** Linhas fixas da tabela (o resto são os fusos escolhidos). */
export function rows(ms, now = Date.now()) {
  const d = new Date(ms);
  return [
    ["Unix (segundos)", String(Math.floor(ms / 1000))],
    ["Unix (milissegundos)", String(ms)],
    ["ISO 8601 (UTC)", d.toISOString()],
    ["Relativo", relative(ms, now)],
    ["Dia da semana", new Intl.DateTimeFormat("pt-BR", { weekday: "long" }).format(d)],
  ];
}
