#!/usr/bin/env node
// Sincroniza a versão do app em todos os manifests.
// Uso: node .claude/skills/release/scripts/bump-version.mjs 0.2.0
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { execSync } from "node:child_process";

const version = process.argv[2];
if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version ?? "")) {
  console.error("uso: bump-version.mjs X.Y.Z");
  process.exit(1);
}

const updated = [];
const missing = [];

function editJson(path, mutate) {
  if (!existsSync(path)) return missing.push(path);
  const raw = readFileSync(path, "utf8");
  const data = JSON.parse(raw);
  mutate(data);
  const eol = raw.includes("\r\n") ? "\r\n" : "\n";
  writeFileSync(path, JSON.stringify(data, null, 2).replace(/\n/g, eol) + eol);
  updated.push(path);
}

editJson("package.json", (d) => (d.version = version));
editJson("ui/sdk/package.json", (d) => (d.version = version));
editJson("src-tauri/tauri.conf.json", (d) => (d.version = version));

const cargo = "src-tauri/Cargo.toml";
if (existsSync(cargo)) {
  const raw = readFileSync(cargo, "utf8");
  // só a primeira `version =` dentro de [package]
  const next = raw.replace(
    /(\[package\][\s\S]*?^version\s*=\s*")[^"]+(")/m,
    `$1${version}$2`,
  );
  if (next === raw) {
    console.error(`não achei version em [package] de ${cargo}`);
    process.exit(1);
  }
  writeFileSync(cargo, next);
  updated.push(cargo);
  try {
    execSync("cargo update -p ocs-tools --offline", { cwd: "src-tauri", stdio: "inherit" });
    updated.push("src-tauri/Cargo.lock");
  } catch {
    console.warn("aviso: cargo update falhou; rode `cargo check` para atualizar o Cargo.lock");
  }
} else {
  missing.push(cargo);
}

console.log(`versão ${version}`);
for (const f of updated) console.log(`  ✔ ${f}`);
for (const f of missing) console.log(`  – ${f} (não existe, ignorado)`);
