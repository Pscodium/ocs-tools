#!/usr/bin/env node
// Baixa o msedgedriver da MESMA versão do WebView2 instalado para e2e/.bin/.
// O tauri-driver usa ele para falar com a webview do app. Idempotente.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const binDir = resolve(import.meta.dirname, "../.bin");
const driver = join(binDir, "msedgedriver.exe");
const versionFile = join(binDir, "msedgedriver.version");

const WEBVIEW2_KEYS = [
  "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
  "HKCU\\SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
];

function webview2Version() {
  for (const key of WEBVIEW2_KEYS) {
    try {
      const out = execFileSync("reg", ["query", key, "/v", "pv"], { encoding: "utf8" });
      const match = out.match(/pv\s+REG_SZ\s+([\d.]+)/);
      if (match) return match[1];
    } catch {
      // tenta a próxima chave
    }
  }
  throw new Error("WebView2 não encontrado no registro");
}

const version = webview2Version();
if (existsSync(driver) && existsSync(versionFile) && readFileSync(versionFile, "utf8") === version) {
  console.log(`msedgedriver ${version} já presente`);
  process.exit(0);
}

mkdirSync(binDir, { recursive: true });
const url = `https://msedgedriver.microsoft.com/${version}/edgedriver_win64.zip`;
console.log(`baixando msedgedriver ${version}…`);
const res = await fetch(url);
if (!res.ok) throw new Error(`download falhou (${res.status}): ${url}`);
const zip = join(binDir, "edgedriver.zip");
writeFileSync(zip, Buffer.from(await res.arrayBuffer()));
// bsdtar do Windows 10+ extrai zip. Caminho explícito: o `tar` do Git (GNU) no PATH
// não lê zip e trata "E:" como host remoto.
const tar = join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe");
execFileSync(tar, ["-xf", "edgedriver.zip", "msedgedriver.exe"], { cwd: binDir });
rmSync(zip);
writeFileSync(versionFile, version);
console.log(`msedgedriver ${version} → ${driver}`);
