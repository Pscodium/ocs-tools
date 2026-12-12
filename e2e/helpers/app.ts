import { execFileSync } from "node:child_process";
import { resolve } from "node:path";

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
