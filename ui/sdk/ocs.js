// @ocs/sdk — Core API do OCS Tools para plugins. Sem dependências.
// O app serve este arquivo em /__sdk/ocs.js para todo plugin:
//   <script type="module">import ocs from "/__sdk/ocs.js";</script>
// Toda chamada é conferida no app contra as `permissions` do manifest.

const internals = window.__TAURI_INTERNALS__;
const call = (cmd, args) => internals.invoke(cmd, args);

/** Sobe só em mudança incompatível (major). */
export const apiVersion = 1;

/** Id do comando do manifest que abriu esta janela. */
export const command = new URLSearchParams(location.search).get("command");

/** `clipboard:write` / `clipboard:read` */
export const clipboard = {
  writeText: (text) => call("clipboard_write_text", { text }),
  readText: () => call("clipboard_read_text"),
};

/** `storage`: chave-valor JSON só deste plugin. */
export const storage = {
  get: (key) => call("storage_get", { key }),
  set: (key, value) => call("storage_set", { key, value }),
  remove: (key) => call("storage_set", { key, value: null }),
};

/** `screen:capture` (comandos `overlay`): frame congelado do monitor, RGBA em pixels físicos. */
export const screen = {
  async frame() {
    const buf = await call("screen_frame");
    const view = new DataView(buf);
    const width = view.getUint32(0, true);
    const height = view.getUint32(4, true);
    return { width, height, data: new Uint8ClampedArray(buf, 8, width * height * 4) };
  },
};

/** `shell:open`: abre http(s) ou mailto no app padrão. */
export const shell = {
  open: (url) => call("shell_open", { url }),
};

/** Janela do próprio plugin. `setSize`/`startDragging` exigem `window`. */
export const win = {
  close: () => call("window_close"),
  show: () => call("window_show"),
  setSize: (width, height) => call("window_set_size", { width, height }),
  startDragging: () => call("window_start_dragging"),
};

/** Fim de um comando `no-view` (ou de qualquer janela): fecha e libera tudo. */
export const done = () => win.close();

export default { apiVersion, command, clipboard, storage, screen, shell, window: win, done };
