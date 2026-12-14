// Sobe a versão de um plugin oficial (plugins/<id>/manifest.json) e roda o unit dele.
//   node scripts/plugin-bump.mjs <id|nome-curto> [patch|minor|major]   (padrão: patch)
// A versão é o que libera o teste do plugin e o reempacotamento na release (ADR 0018).
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dirname, "..");
const [arg, level = "patch"] = process.argv.slice(2);
if (!arg || !["patch", "minor", "major"].includes(level)) {
  console.error("uso: node scripts/plugin-bump.mjs <id> [patch|minor|major]");
  process.exit(2);
}
const id = arg.startsWith("ocs.plugin.") ? arg : `ocs.plugin.${arg}`;
const dir = join(ROOT, "plugins", id);
const file = join(dir, "manifest.json");
if (!existsSync(file)) {
  console.error(`plugin não encontrado: ${id}`);
  process.exit(2);
}
const raw = readFileSync(file, "utf8");
const old = JSON.parse(raw).version;
const [ma, mi, pa] = old.split(".").map(Number);
const next = level === "major" ? `${ma + 1}.0.0` : level === "minor" ? `${ma}.${mi + 1}.0` : `${ma}.${mi}.${pa + 1}`;
// Troca só o campo, preservando a formatação do arquivo.
writeFileSync(file, raw.replace(/("version"\s*:\s*")[^"]+(")/, `$1${next}$2`));
console.log(`${id}: ${old} → ${next}`);

const tests = readdirSync(dir).filter((f) => f.endsWith(".test.mjs")).map((f) => join(dir, f));
if (tests.length) {
  const r = spawnSync(process.execPath, ["--test", ...tests], { stdio: "inherit" });
  process.exit(r.status ?? 1);
}
console.log("(plugin sem unit test)");
