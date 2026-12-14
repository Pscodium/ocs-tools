import { execFileSync } from "node:child_process";

function ps(script: string, input?: string): string {
  return execFileSync("powershell", ["-NoProfile", "-NonInteractive", "-Command", script], {
    encoding: "utf8",
    input,
  }).trim();
}

export function clipboardText(): string {
  return ps("Get-Clipboard -Raw");
}

/** Texto pela entrada padrão (sem escapar aspas na linha de comando). */
export function setClipboardText(text: string): void {
  ps("[Console]::InputEncoding = [Text.Encoding]::UTF8; Set-Clipboard -Value ([Console]::In.ReadToEnd())", text);
}

/** "LxA" da imagem no clipboard, ou "" se não houver imagem. */
export function clipboardImageSize(): string {
  return ps(
    "Add-Type -AssemblyName System.Windows.Forms; $i = [System.Windows.Forms.Clipboard]::GetImage(); if ($i) { \"$($i.Width)x$($i.Height)\" }",
  );
}
