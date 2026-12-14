// Funções puras do plugin JSON (testadas com node --test).

/** Linha e coluna (1-based) de um índice no texto. */
export function lineCol(text, index) {
  const before = text.slice(0, index);
  const line = before.split("\n").length;
  return { line, column: index - before.lastIndexOf("\n") };
}

/**
 * Acha onde o JSON quebra (o `JSON.parse` do V8 nem sempre diz). Só roda
 * depois de um parse que falhou. Devolve `{ index, reason }`.
 */
export function locateError(text) {
  let i = 0;
  const fail = (reason) => {
    throw { index: i, reason };
  };
  const ws = () => {
    while (i < text.length && " \t\n\r".includes(text[i])) i++;
  };
  const expect = (c) => (text[i] === c ? i++ : fail(text[i] === undefined ? `esperava '${c}' e o texto acabou` : `esperava '${c}', veio '${text[i]}'`));
  function string() {
    expect('"');
    while (i < text.length && text[i] !== '"') {
      if (text[i] === "\\") {
        i++;
        if (text[i] === "u") {
          if (!/^[0-9a-fA-F]{4}$/.test(text.slice(i + 1, i + 5))) fail("escape \\u inválido");
          i += 4;
        } else if (!'"\\/bfnrt'.includes(text[i] ?? "")) fail("escape inválido");
      } else if (text.charCodeAt(i) < 0x20) fail("quebra de linha ou caractere de controle dentro de string");
      i++;
    }
    expect('"');
  }
  function value() {
    ws();
    const c = text[i];
    if (c === "{") {
      i++;
      ws();
      if (text[i] === "}") return i++;
      for (;;) {
        ws();
        if (text[i] !== '"') fail(text[i] === "}" ? "vírgula sobrando antes de '}'" : "chave precisa estar entre aspas duplas");
        string();
        ws();
        expect(":");
        value();
        ws();
        if (text[i] === ",") i++;
        else return expect("}");
      }
    }
    if (c === "[") {
      i++;
      ws();
      if (text[i] === "]") return i++;
      for (;;) {
        ws();
        if (text[i] === "]") fail("vírgula sobrando antes de ']'");
        value();
        ws();
        if (text[i] === ",") i++;
        else return expect("]");
      }
    }
    if (c === '"') return string();
    const lit = text.slice(i).match(/^(true|false|null|-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?)/);
    if (lit) return (i += lit[0].length);
    if (c === undefined) fail("o texto acabou antes do valor");
    if (c === "'") fail("use aspas duplas, não simples");
    fail(`valor inesperado '${c}'`);
  }
  try {
    value();
    ws();
    if (i < text.length) fail(`conteúdo sobrando depois do fim ('${text[i]}')`);
    return null;
  } catch (e) {
    if (e && typeof e.index === "number") return e;
    throw e;
  }
}

/** `{ ok, value }` ou `{ ok: false, error, index }` com linha e coluna. */
export function parse(text) {
  try {
    return { ok: true, value: JSON.parse(text) };
  } catch (e) {
    const found = locateError(text);
    if (!found) return { ok: false, error: `JSON inválido: ${e?.message ?? e}` };
    const { line, column } = lineCol(text, found.index);
    return { ok: false, index: found.index, error: `JSON inválido (linha ${line}, coluna ${column}): ${found.reason}` };
  }
}

/** Ordena as chaves de todos os objetos (recursivo); arrays mantêm a ordem. */
export function sortKeys(value) {
  if (Array.isArray(value)) return value.map(sortKeys);
  if (value && typeof value === "object") {
    return Object.fromEntries(
      Object.keys(value)
        .sort((a, b) => a.localeCompare(b))
        .map((k) => [k, sortKeys(value[k])]),
    );
  }
  return value;
}

/** `indent`: número de espaços, `"\t"` ou `0` (minificado). */
export function stringify(value, indent, sorted = false) {
  return JSON.stringify(sorted ? sortKeys(value) : value, null, indent || undefined);
}

/**
 * Divide um caminho em passos: `a.b[0]["c d"].*`, com `$` opcional no início.
 * `*` (ou `[*]`) aplica o resto a cada item.
 */
export function tokenize(path) {
  const steps = [];
  let s = path.trim().replace(/^\$\.?/, "");
  const re = /^(?:\.?([A-Za-z_$][\w$-]*)|\[(\d+)\]|\[(-\d+)\]|\[\s*(["'])((?:\\.|(?!\4).)*)\4\s*\]|\.?\*|\[\*\])/;
  while (s.length) {
    const m = s.match(re);
    if (!m) throw new Error(`caminho inválido perto de "${s.slice(0, 12)}"`);
    if (m[1] !== undefined) steps.push(m[1]);
    else if (m[2] !== undefined || m[3] !== undefined) steps.push(Number(m[2] ?? m[3]));
    else if (m[5] !== undefined) steps.push(m[5].replace(/\\(.)/g, "$1"));
    else steps.push("*");
    s = s.slice(m[0].length);
  }
  return steps;
}

function walk(value, steps) {
  if (!steps.length) return [value];
  const [step, ...rest] = steps;
  if (step === "*") {
    const items = Array.isArray(value) ? value : value && typeof value === "object" ? Object.values(value) : [];
    return items.flatMap((v) => walk(v, rest));
  }
  if (value == null || typeof value !== "object") return [];
  const key = typeof step === "number" && Array.isArray(value) && step < 0 ? value.length + step : step;
  return Object.hasOwn(value, key) ? walk(value[key], rest) : [];
}

/** Resultado de um caminho: um valor, a lista (com `*`) ou erro. */
export function query(value, path) {
  if (!path.trim() || path.trim() === "$") return { ok: true, value };
  try {
    const steps = tokenize(path);
    const found = walk(value, steps);
    if (steps.includes("*")) return { ok: true, value: found };
    if (!found.length) return { ok: false, error: "nada nesse caminho" };
    return { ok: true, value: found[0] };
  } catch (e) {
    return { ok: false, error: e.message };
  }
}

/** Resumo para a barra de status. */
export function describe(value) {
  if (Array.isArray(value)) return `array com ${value.length} ${value.length === 1 ? "item" : "itens"}`;
  if (value && typeof value === "object") {
    const n = Object.keys(value).length;
    return `objeto com ${n} ${n === 1 ? "chave" : "chaves"}`;
  }
  return value === null ? "null" : typeof value;
}
