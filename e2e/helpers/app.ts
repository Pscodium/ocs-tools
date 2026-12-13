import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

/** Build isolada (`tauri.isolated.conf.json`): identifier próprio, não conflita com o app instalado. */
export const APP_NAME = "ocs-tools-isolated";
export const APP_PATH = resolve(import.meta.dirname, `../../src-tauri/target/debug/${APP_NAME}.exe`);

function powershell(script: string): string {
  return execFileSync("powershell", ["-NoProfile", "-NonInteractive", "-Command", script], {
    encoding: "utf8",
  }).trim();
}

/**
 * Processos WebView2 (msedgewebview2) descendentes do app. Zero = nenhuma webview
 * viva, que é o estado de idle exigido pelo ADR 0002.
 */
export function webviewProcessCount(): number {
  const out = powershell(`
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name
    $root = $all | Where-Object { $_.Name -eq '${APP_NAME}.exe' } | Select-Object -First 1
    if (-not $root) { 'NO_APP'; exit }
    $ids = [System.Collections.Generic.List[int]]::new(); $ids.Add([int]$root.ProcessId)
    for ($i = 0; $i -lt $ids.Count; $i++) {
      foreach ($p in $all) { if ($p.ParentProcessId -eq $ids[$i] -and -not $ids.Contains([int]$p.ProcessId)) { $ids.Add([int]$p.ProcessId) } }
    }
    ($all | Where-Object { $ids.Contains([int]$_.ProcessId) -and $_.Name -eq 'msedgewebview2.exe' }).Count
  `);
  if (out === "NO_APP") throw new Error(`${APP_NAME}.exe não está rodando`);
  return Number(out);
}

/** O app vive na tray e não sai quando a janela fecha: encerra entre sessões. */
export function killApp(): void {
  try {
    execFileSync("taskkill", ["/F", "/IM", `${APP_NAME}.exe`], { stdio: "ignore" });
  } catch {
    // não estava rodando
  }
}

/** Título da janela principal do app (o que o Windows mostra), ou "" se nenhuma. */
export function appWindowTitle(): string {
  return powershell(`(Get-Process -Name '${APP_NAME}' -ErrorAction SilentlyContinue | Select-Object -First 1).MainWindowTitle`);
}

/** Identifier da build isolada (`tauri.isolated.conf.json`): pasta de dados própria. */
export const APP_DATA = join(process.env.APPDATA ?? "", "dev.ocs.tools.isolated");
export const EXAMPLE_PLUGIN = resolve(import.meta.dirname, "../../plugins-examples/uuid");

const SETTINGS = join(APP_DATA, "settings.json");
let savedSettings: string | null = null;

/** Altera campos do settings.json antes do app subir; `restoreSettings` desfaz. */
export function patchSettings(patch: Record<string, unknown>): void {
  savedSettings = existsSync(SETTINGS) ? readFileSync(SETTINGS, "utf8") : null;
  const current = savedSettings ? JSON.parse(savedSettings) : {};
  mkdirSync(APP_DATA, { recursive: true });
  writeFileSync(SETTINGS, JSON.stringify({ ...current, ...patch }, null, 2));
}

export function restoreSettings(): void {
  if (savedSettings !== null) writeFileSync(SETTINGS, savedSettings);
  savedSettings = null;
}

export function readSettings(): Record<string, unknown> {
  return JSON.parse(readFileSync(SETTINGS, "utf8"));
}

/** Copia o plugin de exemplo direto para a pasta de plugins (como se já estivesse instalado). */
export function installExamplePlugin(): void {
  const target = join(APP_DATA, "plugins", "dev.exemplo.uuid");
  rmSync(target, { recursive: true, force: true });
  cpSync(EXAMPLE_PLUGIN, target, { recursive: true });
}

/**
 * Copia os plugins oficiais (`plugins/`) direto para a pasta de plugins, como
 * se viessem da loja. O `minAppVersion` é baixado para a versão da build de
 * teste: o que se testa aqui é o plugin, não a checagem de versão (store.e2e).
 */
export function installOfficialPlugins(): void {
  const src = resolve(import.meta.dirname, "../../plugins");
  for (const id of readdirSync(src)) {
    if (!id.startsWith("ocs.plugin.")) continue;
    const target = join(APP_DATA, "plugins", id);
    rmSync(target, { recursive: true, force: true });
    cpSync(join(src, id), target, { recursive: true });
    const manifest = JSON.parse(readFileSync(join(target, "manifest.json"), "utf8"));
    manifest.minAppVersion = "0.1.0";
    writeFileSync(join(target, "manifest.json"), JSON.stringify(manifest, null, 2));
    // Preferências guardadas (`storage`) de execuções anteriores mudariam os padrões.
    rmSync(join(APP_DATA, "storage", `${id}.json`), { force: true });
  }
}

/** Roda um comando via segunda instância (`--open=<tool>/<command>`), como um atalho faria. */
export function runCommand(target: string): void {
  execFileSync(APP_PATH, [`--open=${target}`], { stdio: "ignore", timeout: 10_000 });
}
