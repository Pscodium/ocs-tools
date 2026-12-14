import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { resolve } from "node:path";

// Multi-page: cada janela (paleta, settings, ferramentas) é uma entrada própria,
// para que cada webview carregue só o JS que usa.
export default defineConfig({
  root: "ui",
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    outDir: "../dist",
    emptyOutDir: true,
    target: "es2022",
    rollupOptions: {
      input: {
        palette: resolve(import.meta.dirname, "ui/palette/index.html"),
        ports: resolve(import.meta.dirname, "ui/tools/ports/index.html"),
        pick: resolve(import.meta.dirname, "ui/tools/pick/index.html"),
        pin: resolve(import.meta.dirname, "ui/tools/pin/index.html"),
        pinView: resolve(import.meta.dirname, "ui/tools/pin/view.html"),
        receive: resolve(import.meta.dirname, "ui/tools/receive/index.html"),
        share: resolve(import.meta.dirname, "ui/tools/share/index.html"),
        drop: resolve(import.meta.dirname, "ui/tools/drop/index.html"),
        ocr: resolve(import.meta.dirname, "ui/tools/ocr/index.html"),
        note: resolve(import.meta.dirname, "ui/tools/note/index.html"),
        calc: resolve(import.meta.dirname, "ui/tools/calc/index.html"),
        env: resolve(import.meta.dirname, "ui/tools/env/index.html"),
        ruler: resolve(import.meta.dirname, "ui/tools/ruler/index.html"),
        plugins: resolve(import.meta.dirname, "ui/tools/plugins/index.html"),
      },
    },
  },
});
