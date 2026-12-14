// @ocs/sdk — Core API do OCS Tools para plugins. Sem dependências.
// O app serve este arquivo em /__sdk/ocs.js para todo plugin:
//   <script type="module">import ocs from "/__sdk/ocs.js";</script>
// Toda chamada é conferida no app contra as `permissions` do manifest.

const internals = window.__TAURI_INTERNALS__;
const call = (cmd, args, options) => internals.invoke(cmd, args, options);

/** `{ width, height, data }` (RGBA) ou `ImageData` → corpo binário do IPC. */
function packImage({ width, height, data }) {
  const out = new Uint8Array(8 + data.length);
  const view = new DataView(out.buffer);
  view.setUint32(0, width, true);
  view.setUint32(4, height, true);
  out.set(data, 8);
  return out;
}

async function toBytes(data) {
  if (data instanceof Uint8Array) return data;
  if (data instanceof ArrayBuffer) return new Uint8Array(data);
  if (data instanceof Blob) return new Uint8Array(await data.arrayBuffer());
  if (typeof data === "string") return new TextEncoder().encode(data);
  throw new TypeError("fs.save: use Blob, ArrayBuffer, Uint8Array ou string");
}

/** Sobe só em mudança incompatível (major). */
export const apiVersion = 1;

/** Id do comando do manifest que abriu esta janela. */
export const command = new URLSearchParams(location.search).get("command");

/** `clipboard:write` / `clipboard:read` */
export const clipboard = {
  writeText: (text) => call("clipboard_write_text", { text }),
  readText: () => call("clipboard_read_text"),
  /** Imagem RGBA (`ImageData` ou `{ width, height, data }`), colável em qualquer app. */
  writeImage: (image) => call("clipboard_write_image", packImage(image)),
};

/**
 * `fs:write`: "Salvar como" nativo com o nome sugerido; o plugin nunca vê o caminho.
 * Resolve com o nome do arquivo salvo, ou `null` se o usuário cancelar.
 * Para ler, use o `File` de um drag-drop ou de `<input type="file">`.
 */
export const fs = {
  save: async (name, data) =>
    call("fs_save", await toBytes(data), { headers: { "x-ocs-name": encodeURIComponent(name) } }),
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

/** QR code em SVG (texto até 2953 bytes). Sem permissão: é só cálculo. */
export const qr = {
  svg: (text) => call("qr_svg", { text }),
};

/** Janela do próprio plugin. `setSize`/`startDragging`/`setAlwaysOnTop` exigem `window`. */
export const win = {
  close: () => call("window_close"),
  show: () => call("window_show"),
  setSize: (width, height) => call("window_set_size", { width, height }),
  startDragging: () => call("window_start_dragging"),
  setAlwaysOnTop: (value) => call("window_set_always_on_top", { value }),
};

/** Fim de um comando `no-view` (ou de qualquer janela): fecha e libera tudo. */
export const done = () => win.close();

export default { apiVersion, command, clipboard, storage, screen, shell, fs, qr, window: win, done };
