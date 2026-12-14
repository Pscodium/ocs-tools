// Motor da ocs-calc: expressões com unidades (px/rem/pt, bytes) e conversão
// "<conta> em <unidade>". Roda na paleta a cada tecla: tem que ser barato e
// nunca lançar para fora de `evaluate`.

type Dim = "length" | "data";

interface Unit {
  dim: Dim;
  /** Quantos da unidade base (px ou byte) cabem em 1 desta. */
  factor: number;
  label: string;
}

/** 1rem = 16px (padrão dos navegadores). Bytes em base 1024, como o Windows mostra. */
const UNITS: Record<string, Unit> = {
  px: { dim: "length", factor: 1, label: "px" },
  rem: { dim: "length", factor: 16, label: "rem" },
  pt: { dim: "length", factor: 4 / 3, label: "pt" },
  b: { dim: "data", factor: 1, label: "B" },
  kb: { dim: "data", factor: 1024, label: "KB" },
  mb: { dim: "data", factor: 1024 ** 2, label: "MB" },
  gb: { dim: "data", factor: 1024 ** 3, label: "GB" },
  tb: { dim: "data", factor: 1024 ** 4, label: "TB" },
};
const BASES: Record<string, number> = { hex: 16, bin: 2, oct: 8, dec: 10 };
const CONVERT_WORDS = ["em", "para", "to", "in", "->"];

const FUNCTIONS: Record<string, (...a: number[]) => number> = {
  sqrt: Math.sqrt,
  raiz: Math.sqrt,
  abs: Math.abs,
  round: Math.round,
  floor: Math.floor,
  ceil: Math.ceil,
  sin: Math.sin,
  cos: Math.cos,
  tan: Math.tan,
  log: Math.log10,
  ln: Math.log,
  min: Math.min,
  max: Math.max,
};
const CONSTANTS: Record<string, number> = { pi: Math.PI, e: Math.E };

interface Quantity {
  n: number;
  dim: Dim | null;
  /** Unidade em que o usuário escreveu (para mostrar o resultado nela). */
  unit: Unit | null;
  percent?: boolean;
}

type Token =
  | { t: "num"; v: number }
  | { t: "id"; v: string }
  | { t: "op"; v: string };

class CalcError extends Error {}


function tokenize(src: string): Token[] {
  const out: Token[] = [];
  let i = 0;
  while (i < src.length) {
    const c = src[i];
    if (/\s/.test(c)) {
      i++;
      continue;
    }
    const rest = src.slice(i);
    const based = /^0([xb])([0-9a-f]+)/i.exec(rest);
    if (based) {
      const radix = based[1].toLowerCase() === "x" ? 16 : 2;
      if (radix === 2 && /[^01]/.test(based[2])) throw new CalcError("binário inválido");
      out.push({ t: "num", v: parseInt(based[2], radix) });
      i += based[0].length;
      continue;
    }
    // Vírgula decimal (pt-BR) ou ponto; sem separador de milhar. "1,5" = 1.5.
    // Argumentos de função: "max(1; 2)" ou "max(1, 2)" (vírgula com espaço).
    const num = /^(\d+(?:[.,]\d+)?|[.,]\d+)(?:e[+-]?\d+)?/i.exec(rest);
    if (num) {
      out.push({ t: "num", v: Number(num[0].replace(",", ".")) });
      i += num[0].length;
      continue;
    }
    if (rest.startsWith("->")) {
      out.push({ t: "id", v: "->" });
      i += 2;
      continue;
    }
    if (rest.startsWith("**")) {
      out.push({ t: "op", v: "^" });
      i += 2;
      continue;
    }
    if ("+-*/^%()×÷;,".includes(c)) {
      out.push({ t: "op", v: c === "×" ? "*" : c === "÷" ? "/" : c === ";" ? "," : c });
      i++;
      continue;
    }
    const id = /^[a-zà-ú]+/i.exec(rest);
    if (id) {
      out.push({ t: "id", v: id[0].toLowerCase() });
      i += id[0].length;
      continue;
    }
    throw new CalcError(`caractere inesperado '${c}'`);
  }
  return out;
}

class Parser {
  private i = 0;
  private tokens: Token[];
  constructor(tokens: Token[]) {
    this.tokens = tokens;
  }

  private peek(): Token | undefined {
    return this.tokens[this.i];
  }
  private isOp(v: string): boolean {
    const t = this.peek();
    return t?.t === "op" && t.v === v;
  }
  private next(): Token {
    const t = this.tokens[this.i++];
    if (!t) throw new CalcError("expressão incompleta");
    return t;
  }
  done(): boolean {
    return this.i >= this.tokens.length;
  }
  rest(): Token[] {
    return this.tokens.slice(this.i);
  }

  expr(): Quantity {
    let left = this.term();
    while (this.isOp("+") || this.isOp("-")) {
      const op = this.next().v;
      const right = this.term();
      left = addSub(left, right, op === "+" ? 1 : -1);
    }
    return left;
  }

  private term(): Quantity {
    let left = this.power();
    while (this.isOp("*") || this.isOp("/")) {
      const op = this.next().v;
      const right = this.power();
      left = op === "*" ? mul(left, right) : div(left, right);
    }
    return left;
  }

  private power(): Quantity {
    const base = this.unary();
    if (this.isOp("^")) {
      this.next();
      const exp = this.power(); // associativo à direita
      if (base.dim || exp.dim) throw new CalcError("potência só de números puros");
      return plain(base.n ** exp.n);
    }
    return base;
  }

  private unary(): Quantity {
    if (this.isOp("-")) {
      this.next();
      const q = this.unary();
      return { ...q, n: -q.n };
    }
    if (this.isOp("+")) {
      this.next();
      return this.unary();
    }
    return this.postfix();
  }

  private postfix(): Quantity {
    let q = this.primary();
    const t = this.peek();
    if (t?.t === "id" && UNITS[t.v] && !q.dim) {
      this.next();
      const unit = UNITS[t.v];
      q = { n: q.n * unit.factor, dim: unit.dim, unit };
    }
    if (this.isOp("%")) {
      this.next();
      q = { ...q, n: q.n / 100, percent: true };
    }
    return q;
  }

  private primary(): Quantity {
    const t = this.next();
    if (t.t === "num") return plain(t.v);
    if (t.t === "op" && t.v === "(") {
      const q = this.expr();
      if (!this.isOp(")")) throw new CalcError("falta ')'");
      this.next();
      return q;
    }
    if (t.t === "id") {
      if (t.v in CONSTANTS) return plain(CONSTANTS[t.v]);
      const fn = FUNCTIONS[t.v];
      if (fn) {
        if (!this.isOp("(")) throw new CalcError(`use ${t.v}(…)`);
        this.next();
        const args: number[] = [];
        if (!this.isOp(")")) {
          for (;;) {
            const a = this.expr();
            if (a.dim) throw new CalcError(`${t.v}() só aceita números puros`);
            args.push(a.n);
            if (this.isOp(",")) {
              this.next();
              continue;
            }
            break;
          }
        }
        if (!this.isOp(")")) throw new CalcError("falta ')'");
        this.next();
        return plain(fn(...args));
      }
    }
    throw new CalcError(`não entendi '${t.v}'`);
  }
}

function plain(n: number): Quantity {
  return { n, dim: null, unit: null };
}

function addSub(a: Quantity, b: Quantity, sign: 1 | -1): Quantity {
  // "200 + 10%" = 220: porcentagem soma sobre o valor da esquerda.
  if (b.percent && !b.dim) return { ...a, n: a.n * (1 + sign * b.n), percent: false };
  if (a.dim && b.dim && a.dim !== b.dim) throw new CalcError("unidades incompatíveis");
  const dim = a.dim ?? b.dim;
  // Número puro somado a grandeza vale na unidade dela: "1rem + 1" = 2rem.
  const unit = a.unit ?? b.unit;
  const an = a.dim ? a.n : a.n * (unit?.factor ?? 1);
  const bn = b.dim ? b.n : b.n * (unit?.factor ?? 1);
  return { n: an + sign * bn, dim, unit };
}

function mul(a: Quantity, b: Quantity): Quantity {
  if (a.dim && b.dim) throw new CalcError("não dá para multiplicar duas unidades");
  return { n: a.n * b.n, dim: a.dim ?? b.dim, unit: a.unit ?? b.unit };
}

function div(a: Quantity, b: Quantity): Quantity {
  if (b.n === 0) throw new CalcError("divisão por zero");
  if (a.dim && b.dim) {
    if (a.dim !== b.dim) throw new CalcError("unidades incompatíveis");
    return plain(a.n / b.n); // razão: 1GB / 512MB = 2
  }
  if (b.dim) throw new CalcError("não dá para dividir por uma unidade");
  return { n: a.n / b.n, dim: a.dim, unit: a.unit };
}

/** Até 10 algarismos significativos, sem zeros à direita nem notação científica à toa. */
export function formatNumber(n: number): string {
  if (!Number.isFinite(n)) throw new CalcError("resultado não é finito");
  if (Object.is(n, -0) || Math.abs(n) < 1e-12) return "0";
  const abs = Math.abs(n);
  if (abs >= 1e15 || abs < 1e-6) return n.toPrecision(10).replace(/\.?0+e/, "e");
  const s = Number(n.toPrecision(10)).toString();
  return s.includes("e") ? n.toFixed(6).replace(/\.?0+$/, "") : s;
}

function inBase(n: number, base: number): string {
  if (!Number.isInteger(n)) throw new CalcError("conversão de base só para inteiros");
  const prefix = { 16: "0x", 2: "0b", 8: "0o", 10: "" }[base] ?? "";
  const s = Math.abs(n).toString(base);
  return (n < 0 ? "-" : "") + prefix + (base === 16 ? s.toUpperCase() : s);
}

export interface CalcResult {
  /** Texto pronto para mostrar e copiar. */
  text: string;
}

/**
 * Avalia `input`. `null` = não parece uma conta (a paleta segue só com a busca).
 * Erro em algo que parece conta também devolve `null` na paleta; a janela da
 * calculadora usa `explain` para mostrar o motivo.
 */
export function evaluate(input: string): CalcResult | null {
  try {
    return explain(input);
  } catch {
    return null;
  }
}

/** Como `evaluate`, mas lança `Error` com a mensagem quando a conta está errada. */
export function explain(input: string): CalcResult | null {
  const src = input.trim();
  if (!src || !/\d|\bpi\b/i.test(src)) return null;
  const tokens = tokenize(src);
  // Sozinho, um número (ou "16px") não é conta: é busca.
  const hasWork = tokens.some(
    (t) => (t.t === "op" && t.v !== "(" && t.v !== ")") || (t.t === "id" && (FUNCTIONS[t.v] || CONVERT_WORDS.includes(t.v) || t.v in CONSTANTS)),
  );
  const firstIsNumberish =
    tokens[0]?.t === "num" ||
    (tokens[0]?.t === "op" && "(-+".includes(tokens[0].v)) ||
    (tokens[0]?.t === "id" && (FUNCTIONS[tokens[0].v] !== undefined || tokens[0].v in CONSTANTS));
  if (!hasWork || !firstIsNumberish) return null;

  // "<conta> em <alvo>": o alvo é a última palavra depois de uma palavra de conversão.
  let target: string | null = null;
  let body = tokens;
  const k = tokens.findIndex((t) => t.t === "id" && CONVERT_WORDS.includes(t.v));
  if (k >= 0) {
    const tail = tokens.slice(k + 1);
    if (tail.length !== 1 || tail[0].t !== "id") throw new CalcError("use '<conta> em <unidade>'");
    target = tail[0].v;
    body = tokens.slice(0, k);
  }

  const parser = new Parser(body);
  const q = parser.expr();
  if (!parser.done()) throw new CalcError(`sobrou '${parser.rest()[0].v}'`);

  if (target !== null) {
    if (target in BASES) {
      if (q.dim) throw new CalcError("conversão de base só para números puros");
      return { text: inBase(q.n, BASES[target]) };
    }
    const unit = UNITS[target];
    if (!unit) throw new CalcError(`unidade desconhecida '${target}'`);
    // Número puro convertido: "16 em rem" entende a unidade base (px ou byte).
    if (q.dim && q.dim !== unit.dim) throw new CalcError("unidades incompatíveis");
    return { text: `${formatNumber(q.n / unit.factor)} ${unit.label}` };
  }
  if (q.unit) return { text: `${formatNumber(q.n / q.unit.factor)} ${q.unit.label}` };
  return { text: formatNumber(q.n) };
}
