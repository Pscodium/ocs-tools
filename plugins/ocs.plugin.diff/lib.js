// Diff de texto. Puro: testado em lib.test.mjs.
// Myers O((N+M)·D) sobre linhas; nas linhas trocadas, diff de palavras.

/** Sequência de operações { op: "eq" | "del" | "ins", a?, b? } (índices em a e b). */
export function diffSeq(a, b, eq = (x, y) => x === y) {
  const n = a.length;
  const m = b.length;
  const max = n + m;
  const off = max + 1;
  const v = new Int32Array(2 * max + 3);
  const trace = [];
  outer: for (let d = 0; d <= max; d++) {
    trace.push(v.slice());
    for (let k = -d; k <= d; k += 2) {
      let x = k === -d || (k !== d && v[off + k - 1] < v[off + k + 1]) ? v[off + k + 1] : v[off + k - 1] + 1;
      let y = x - k;
      while (x < n && y < m && eq(a[x], b[y])) {
        x++;
        y++;
      }
      v[off + k] = x;
      if (x >= n && y >= m) break outer;
    }
  }
  // Volta pelo trace montando o caminho.
  const ops = [];
  let x = n;
  let y = m;
  for (let d = trace.length - 1; d > 0; d--) {
    const vd = trace[d];
    const k = x - y;
    const prevK = k === -d || (k !== d && vd[off + k - 1] < vd[off + k + 1]) ? k + 1 : k - 1;
    const prevX = vd[off + prevK];
    const prevY = prevX - prevK;
    while (x > prevX && y > prevY) ops.push({ op: "eq", a: --x, b: --y });
    if (x === prevX) ops.push({ op: "ins", b: --y });
    else ops.push({ op: "del", a: --x });
  }
  while (x > 0 && y > 0) ops.push({ op: "eq", a: --x, b: --y });
  return ops.reverse();
}

const norm = (opts) => (s) => {
  let t = s;
  if (opts.ignoreCase) t = t.toLowerCase();
  if (opts.ignoreWhitespace) t = t.replace(/\s+/g, " ").trim();
  return t;
};

function lines(text) {
  const out = text.replace(/\r\n?/g, "\n").split("\n");
  if (out.length > 1 && out[out.length - 1] === "") out.pop();
  return out;
}

const tokens = (s) => s.match(/\s+|[\p{L}\p{N}_]+|[^\s\p{L}\p{N}_]/gu) ?? [];

/** Diff de palavras entre duas linhas: partes { text, changed } de cada lado. */
export function wordDiff(left, right) {
  const a = tokens(left);
  const b = tokens(right);
  const l = [];
  const r = [];
  const push = (arr, text, changed) => {
    const last = arr[arr.length - 1];
    if (last && last.changed === changed) last.text += text;
    else arr.push({ text, changed });
  };
  for (const o of diffSeq(a, b)) {
    if (o.op === "eq") {
      push(l, a[o.a], false);
      push(r, b[o.b], false);
    } else if (o.op === "del") push(l, a[o.a], true);
    else push(r, b[o.b], true);
  }
  return { left: l, right: r };
}

/**
 * Linhas lado a lado: { type: "eq"|"chg"|"del"|"ins", left: {n, text}|null, right: {n, text}|null, words? }.
 * Um bloco de removidas seguido de inseridas vira linhas "chg" pareadas.
 */
export function sideBySide(textA, textB, opts = {}) {
  const a = lines(textA);
  const b = lines(textB);
  const key = norm(opts);
  const ka = a.map(key);
  const kb = b.map(key);
  const ops = diffSeq(ka, kb);
  const rows = [];
  let dels = [];
  let inss = [];
  const flush = () => {
    const pairs = Math.min(dels.length, inss.length);
    for (let i = 0; i < Math.max(dels.length, inss.length); i++) {
      const L = i < dels.length ? { n: dels[i] + 1, text: a[dels[i]] } : null;
      const R = i < inss.length ? { n: inss[i] + 1, text: b[inss[i]] } : null;
      if (i < pairs) rows.push({ type: "chg", left: L, right: R, words: wordDiff(L.text, R.text) });
      else rows.push({ type: L ? "del" : "ins", left: L, right: R });
    }
    dels = [];
    inss = [];
  };
  for (const o of ops) {
    if (o.op === "del") dels.push(o.a);
    else if (o.op === "ins") inss.push(o.b);
    else {
      flush();
      rows.push({ type: "eq", left: { n: o.a + 1, text: a[o.a] }, right: { n: o.b + 1, text: b[o.b] } });
    }
  }
  flush();
  return rows;
}

export function stats(rows) {
  const s = { added: 0, removed: 0, changed: 0 };
  for (const r of rows) {
    if (r.type === "ins") s.added++;
    else if (r.type === "del") s.removed++;
    else if (r.type === "chg") s.changed++;
  }
  return s;
}

/** Diff unificado simples (para copiar). */
export function unified(rows) {
  const out = [];
  for (const r of rows) {
    if (r.type === "eq") out.push(`  ${r.left.text}`);
    if (r.left && r.type !== "eq") out.push(`- ${r.left.text}`);
    if (r.right && r.type !== "eq") out.push(`+ ${r.right.text}`);
  }
  return out.join("\n");
}
