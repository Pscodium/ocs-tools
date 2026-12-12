// Helpers mínimos sobre o IPC do Tauri. Só `core` (invoke): o módulo `window`
// da @tauri-apps/api puxa ~30 KB que as janelas não usam.
import { invoke } from "@tauri-apps/api/core";

export { invoke };

interface TauriInternals {
  metadata: { currentWindow: { label: string } };
}

export function currentLabel(): string {
  return (window as unknown as { __TAURI_INTERNALS__: TauriInternals }).__TAURI_INTERNALS__.metadata
    .currentWindow.label;
}

/** Fecha (destrói) a janela atual. Precisa de `core:window:allow-close` na capability. */
export function closeSelf(): Promise<void> {
  return invoke("plugin:window|close", { label: currentLabel() });
}

/** Mostra e foca a janela atual (overlays e pins nascem invisíveis). */
export async function showSelf(): Promise<void> {
  const label = currentLabel();
  await invoke("plugin:window|show", { label });
  await invoke("plugin:window|set_focus", { label });
}
