// E2E seletivo (ADR 0018). Decide quais specs precisam rodar comparando o hash
// do que cada spec depende com o último hash que passou (e2e/status.json).
//
//   node scripts/affected.mjs              → relatório: o que está pendente e por quê
//   node scripts/affected.mjs --json       → { stale: [...], pointer: [...] }
//   node scripts/affected.mjs --check      → falha se um plugin oficial mudou sem bump de versão
//   node scripts/affected.mjs --run        → build isolada + só os specs pendentes (ponteiro por último, com aviso)
//       --all                              → todos os specs
//       --only a,b                         → só esses
//       --no-build                         → pula a build isolada (já feita)
//       --no-wait                          → sem contagem antes dos specs de ponteiro (CI)
//   node scripts/affected.mjs --mark a,b   → grava a,b como verdes no estado atual (uso manual, com cuidado)
//   node scripts/affected.mjs --pull-ci    → importa as specs que o CI (job e2e) já validou para este código
//   node scripts/affected.mjs --merge F   → importa entradas de outro status.json (ex.: artefato do CI) que batem com o hash atual
//
// Hash de uma spec = arquivos GLOBAIS (roots sem dono) + caminhos dela + pasta do plugin + o próprio .e2e.ts + a entrada no impact.json.
// Mudou core/api/sdk/config → todas ficam pendentes. Mudou ui/tools/ports → só ports.
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dirname, "..");
const IMPACT = join(ROOT, "e2e/impact.json");
const STATUS = process.env.E2E_STATUS ?? join(ROOT, "e2e/status.json");
const RESULTS = join(ROOT, "e2e/logs/results");

const args = process.argv.slice(2);
const has = (f) => args.includes(f);
const opt = (f) => {
  const i = args.indexOf(f);
  return i >= 0 ? args[i + 1] : undefined;
};

const impact = JSON.parse(readFileSync(IMPACT, "utf8"));
const specNames = Object.keys(impact.specs);

function listFiles() {
  const out = execFileSync("git", ["ls-files", "-co", "--exclude-standard", "-z"], { cwd: ROOT, encoding: "utf8" });
  return [...new Set(out.split("\0").filter(Boolean))]
    .filter((f) => existsSync(join(ROOT, f)))
    .filter((f) => !impact.ignore.some((s) => f.endsWith(s)))
    .sort();
}

const files = listFiles();
const under = (f, prefixes) => prefixes.some((p) => (p.endsWith("/") ? f.startsWith(p) : f === p));

// A versão do app muda a cada release (bump-version.mjs) e não muda comportamento:
// nesses arquivos só o campo de versão DO APP vira marcador (dependências com o
// mesmo número continuam contando), senão toda release deixaria as specs pendentes.
const VERSIONED = {
  "package.json": [/^(\s*"version"\s*:\s*)"[^"]*"/m],
  "ui/sdk/package.json": [/^(\s*"version"\s*:\s*)"[^"]*"/m],
  "src-tauri/tauri.conf.json": [/^(\s*"version"\s*:\s*)"[^"]*"/m],
  "src-tauri/Cargo.toml": [/^(version\s*=\s*)"[^"]*"/m],
  "src-tauri/Cargo.lock": [/(name = "ocs-tools"\nversion = )"[^"]*"/],
};

const fileHash = new Map();
function hashOf(f) {
  if (!fileHash.has(f)) {
    // CRLF/LF não muda o hash (checkout no Windows x CI).
    let text = readFileSync(join(ROOT, f)).toString("latin1").replace(/\r\n/g, "\n");
    for (const re of VERSIONED[f] ?? []) text = text.replace(re, '$1"@app@"');
    fileHash.set(f, createHash("sha1").update(text, "latin1").digest("hex"));
  }
  return fileHash.get(f);
}
function hashList(list, extra = "") {
  const h = createHash("sha256").update(extra);
  for (const f of list) h.update(`${f}\0${hashOf(f)}\n`);
  return h.digest("hex").slice(0, 16);
}

const owned = specNames.flatMap((n) => impact.specs[n].paths ?? []);
const globalFiles = files.filter(
  (f) => under(f, impact.roots) && !under(f, owned) && !under(f, impact.untested ?? []),
);
const globalHash = hashList(globalFiles);

function pluginFiles(id) {
  return files.filter((f) => f.startsWith(`plugins/${id}/`));
}
function pluginVersion(id) {
  return JSON.parse(readFileSync(join(ROOT, "plugins", id, "manifest.json"), "utf8")).version;
}

function specHash(name) {
  const s = impact.specs[name];
  const own = files.filter(
    (f) => under(f, s.paths ?? []) || f === `e2e/specs/${name}.e2e.ts` || (s.plugin && f.startsWith(`plugins/${s.plugin}/`)),
  );
  return { hash: hashList(own, `${globalHash}|${JSON.stringify(s)}`), own };
}

function loadStatus() {
  return existsSync(STATUS) ? JSON.parse(readFileSync(STATUS, "utf8")) : { specs: {}, plugins: {} };
}
function saveStatus(st) {
  const sorted = (o) => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a.localeCompare(b)));
  writeFileSync(STATUS, JSON.stringify({ specs: sorted(st.specs), plugins: sorted(st.plugins) }, null, 2) + "\n");
}

function computeStale(status) {
  return specNames.filter((n) => status.specs[n]?.hash !== specHash(n).hash);
}

/** Plugin oficial com conteúdo diferente do último testado e mesma versão = esqueceram o bump. */
function checkBumps(status) {
  const errors = [];
  for (const id of readdirSync(join(ROOT, "plugins")).filter((d) => d.startsWith("ocs.plugin."))) {
    const rec = status.plugins[id];
    if (!rec) continue;
    const now = hashList(pluginFiles(id));
    if (now !== rec.hash && pluginVersion(id) === rec.version) {
      errors.push(`${id}: código mudou e a versão continua ${rec.version}. Rode a skill plugin-versao (ou scripts/plugin-bump.mjs).`);
    }
  }
  return errors;
}

function mark(status, names) {
  const today = new Date().toISOString().slice(0, 10);
  for (const n of names) {
    const s = impact.specs[n];
    if (!s) throw new Error(`spec desconhecida: ${n}`);
    status.specs[n] = { hash: specHash(n).hash, date: today };
    if (s.plugin) status.plugins[s.plugin] = { version: pluginVersion(s.plugin), hash: hashList(pluginFiles(s.plugin)), date: today };
  }
}

function why(name, status) {
  const prev = status.specs[name];
  if (!prev) return "nunca passou";
  return "mudou algo de que ela depende";
}

function run(cmd, cmdArgs, env = {}) {
  const r = spawnSync(cmd, cmdArgs, { cwd: ROOT, stdio: "inherit", shell: true, env: { ...process.env, ...env } });
  return r.status ?? 1;
}

function runWdio(list) {
  if (!list.length) return [];
  rmSync(RESULTS, { recursive: true, force: true });
  mkdirSync(RESULTS, { recursive: true });
  run("pnpm", ["-C", "e2e", "test"], { E2E_SPECS: list.join(",") });
  return readdirSync(RESULTS)
    .map((f) => JSON.parse(readFileSync(join(RESULTS, f), "utf8")))
    .filter((r) => r.failures === 0)
    .map((r) => r.spec);
}

async function countdown(names) {
  console.log(`\n⚠️  Specs de PONTEIRO a seguir (${names.join(", ")}). Não mexa no mouse/teclado.`);
  for (let i = 5; i > 0; i--) {
    process.stdout.write(`\x07  começa em ${i}s...\r`);
    await new Promise((ok) => setTimeout(ok, 1000));
  }
  console.log("");
}

// ---------------------------------------------------------------------------

const status = loadStatus();

if (has("--check")) {
  const errors = checkBumps(status);
  for (const e of errors) console.error(`✗ ${e}`);
  if (errors.length) process.exit(1);
  console.log("✓ versões de plugins ok");
  process.exit(0);
}

if (opt("--mark")) {
  mark(status, opt("--mark").split(","));
  saveStatus(status);
  console.log(`marcadas: ${opt("--mark")}`);
  process.exit(0);
}

if (has("--pull-ci")) {
  // Baixa o status.json do último CI concluído desta branch (verde ou não: só as specs
  // que passaram estão nele) e importa o que bate com o código local.
  const gh = (a) => execFileSync("gh", a, { cwd: ROOT, encoding: "utf8" }).trim();
  const branch = execFileSync("git", ["branch", "--show-current"], { cwd: ROOT, encoding: "utf8" }).trim();
  const id = gh(["run", "list", "--workflow", "ci.yml", "--branch", branch, "--status", "completed", "--limit", "1", "--json", "databaseId", "-q", ".[0].databaseId"]);
  if (!id) {
    console.log("nenhum CI concluído nesta branch");
    process.exit(0);
  }
  const dir = join(ROOT, "e2e/logs/ci-status");
  rmSync(dir, { recursive: true, force: true });
  try {
    gh(["run", "download", id, "-n", "e2e-status", "-D", dir]);
  } catch {
    console.log(`CI ${id} não publicou e2e-status (nada pendente lá?)`);
    process.exit(0);
  }
  args.push("--merge", join(dir, "status.json"));
}

if (opt("--merge")) {
  const other = JSON.parse(readFileSync(opt("--merge"), "utf8"));
  const ok = Object.entries(other.specs ?? {})
    .filter(([n, rec]) => impact.specs[n] && rec.hash === specHash(n).hash)
    .map(([n]) => n);
  mark(status, ok);
  saveStatus(status);
  console.log(`importadas ${ok.length}: ${ok.join(", ") || "(nenhuma bate com o código atual)"}`);
  process.exit(0);
}

let selected = has("--all") ? specNames : opt("--only") ? opt("--only").split(",") : computeStale(status);
const pointer = selected.filter((n) => impact.specs[n].pointer);
const calm = selected.filter((n) => !impact.specs[n].pointer);

if (has("--json")) {
  console.log(JSON.stringify({ stale: selected, pointer }));
  process.exit(0);
}

if (!has("--run")) {
  if (!selected.length) console.log("✓ e2e em dia: nenhuma spec pendente.");
  else {
    console.log(`${selected.length}/${specNames.length} spec(s) pendente(s):`);
    for (const n of selected) console.log(`  ${impact.specs[n].pointer ? "🖱️ " : "  "} ${n}  (${why(n, status)})`);
  }
  const errors = checkBumps(status);
  for (const e of errors) console.error(`✗ ${e}`);
  process.exit(errors.length ? 1 : 0);
}

const bumpErrors = checkBumps(status);
if (bumpErrors.length) {
  for (const e of bumpErrors) console.error(`✗ ${e}`);
  process.exit(1);
}
if (!selected.length) {
  console.log("✓ e2e em dia: nada a rodar (nem a build).");
  process.exit(0);
}
console.log(`rodando ${selected.length}/${specNames.length}: ${calm.join(", ")}${pointer.length ? ` | ponteiro: ${pointer.join(", ")}` : ""}`);
if (!has("--no-build") && run("pnpm", ["build:isolated"]) !== 0) process.exit(1);

const passed = runWdio(calm);
if (pointer.length) {
  if (!has("--no-wait")) await countdown(pointer);
  passed.push(...runWdio(pointer));
}
mark(status, passed);
saveStatus(status);

const failed = selected.filter((n) => !passed.includes(n));
console.log(`\n✓ ${passed.length} passaram${failed.length ? ` | ✗ falharam: ${failed.join(", ")}` : ""}. Estado salvo em e2e/status.json.`);
process.exit(failed.length ? 1 : 0);
