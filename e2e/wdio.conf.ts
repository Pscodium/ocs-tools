import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import { createConnection } from "node:net";
import { homedir } from "node:os";
import { basename, resolve } from "node:path";
import { APP_PATH, installExamplePlugin, installOfficialPlugins, killApp, patchSettings, restoreSettings } from "./helpers/app.ts";

const PORT = 4444;
const tauriDriverPath = resolve(homedir(), ".cargo/bin/tauri-driver.exe");
const nativeDriverPath = resolve(import.meta.dirname, ".bin/msedgedriver.exe");

let tauriDriver: ChildProcess | undefined;

// Loja local (build de e2e lê OCS_STORE_DIR em vez do GitHub, ADR 0015).
const STORE_DIR = resolve(import.meta.dirname, ".store");
process.env.OCS_STORE_DIR = STORE_DIR;

/** O que cada spec abre (`--open=<alvo>`). Uma sessão por spec. */
const OPEN_BY_SPEC: Record<string, string> = {
  palette: "palette",
  "palette-tool": "palette",
  welcome: "welcome",
  ports: "dev.ocs.ports",
  pick: "dev.ocs.pick",
  pin: "dev.ocs.pin",
  share: "dev.ocs.share",
  drop: "dev.ocs.drop",
  ruler: "dev.ocs.ruler",
  plugins: "dev.ocs.plugins",
  store: "dev.ocs.plugins",
  "plugin-uuid": "dev.exemplo.uuid",
  "plugin-img": "ocs.plugin.img",
  "plugin-blur": "ocs.plugin.blur",
  ocr: "dev.ocs.ocr",
  receive: "dev.ocs.receive",
};

function openTarget(specs: string[]): string {
  const name = basename(specs[0] ?? "").replace(/\.e2e\.ts$/, "");
  const target = OPEN_BY_SPEC[name];
  if (!target) throw new Error(`spec '${name}' sem alvo em OPEN_BY_SPEC (wdio.conf.ts)`);
  return target;
}

function waitForPort(port: number, timeoutMs = 10_000): Promise<void> {
  const deadline = Date.now() + timeoutMs;
  return new Promise((ok, fail) => {
    const attempt = () => {
      const socket = createConnection(port, "127.0.0.1");
      socket.once("connect", () => {
        socket.end();
        ok();
      });
      socket.once("error", () => {
        socket.destroy();
        if (Date.now() > deadline) fail(new Error(`tauri-driver não abriu a porta ${port}`));
        else setTimeout(attempt, 100);
      });
    };
    attempt();
  });
}

export const config: WebdriverIO.Config = {
  runner: "local",
  specs: ["./specs/**/*.e2e.ts"],
  maxInstances: 1,
  hostname: "127.0.0.1",
  port: PORT,
  capabilities: [
    {
      // O app sobe sem janela (só tray); `--open=<alvo>` (definido em beforeSession)
      // cria a webview que o driver controla.
      "tauri:options": { application: APP_PATH, args: [] },
    } as WebdriverIO.Capabilities,
  ],
  logLevel: "warn",
  framework: "mocha",
  reporters: ["spec"],
  mochaOpts: { ui: "bdd", timeout: 60_000 },
  waitforTimeout: 10_000,

  onPrepare: () => {
    execFileSync(process.execPath, [
      resolve(import.meta.dirname, "../scripts/build-plugins.mjs"),
      "--src",
      resolve(import.meta.dirname, "fixtures/plugins"),
      "--out",
      STORE_DIR,
    ]);
  },

  beforeSession: async (_config, capabilities, specs) => {
    const options = (capabilities as Record<string, { args: string[] }>)["tauri:options"];
    options.args = [`--open=${openTarget(specs)}`];
    killApp();
    // O app lê os plugins no start: o spec do plugin precisa dele já na pasta.
    if (basename(specs[0] ?? "").startsWith("plugin-")) {
      installExamplePlugin();
      installOfficialPlugins();
    }
    // Boas-vindas com tema forçado: claro aparece mesmo com o Windows escuro.
    if (basename(specs[0] ?? "") === "welcome.e2e.ts") patchSettings({ theme: "light", onboarded: false });
    tauriDriver = spawn(tauriDriverPath, ["--native-driver", nativeDriverPath], {
      stdio: ["ignore", "inherit", "inherit"],
    });
    await waitForPort(PORT);
  },

  afterSession: () => {
    tauriDriver?.kill();
    killApp();
    restoreSettings();
  },
};
