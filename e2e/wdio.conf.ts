import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createConnection } from "node:net";
import { homedir } from "node:os";
import { basename, resolve } from "node:path";
import { setClipboardText } from "./helpers/clipboard.ts";
import { APP_PATH, installExamplePlugin, installOfficialPlugins, killApp, patchSettings, restoreSettings } from "./helpers/app.ts";

const PORT = 4444;
const tauriDriverPath = resolve(homedir(), ".cargo/bin/tauri-driver.exe");
const nativeDriverPath = resolve(import.meta.dirname, ".bin/msedgedriver.exe");

let tauriDriver: ChildProcess | undefined;

// Loja local (build de e2e lê OCS_STORE_DIR em vez do GitHub, ADR 0015).
const STORE_DIR = resolve(import.meta.dirname, ".store");
process.env.OCS_STORE_DIR = STORE_DIR;

/** Registro das specs (alvo do `--open`, clipboard, impacto): e2e/impact.json (ADR 0018). */
type SpecInfo = { open: string; clipboard?: string; pointer?: boolean; plugin?: string; paths?: string[] };
const IMPACT: Record<string, SpecInfo> = JSON.parse(
  readFileSync(resolve(import.meta.dirname, "impact.json"), "utf8"),
).specs;
const RESULTS = resolve(import.meta.dirname, "logs/results");
const specName = (specs: string[]) => basename(specs[0] ?? "").replace(/\.e2e\.ts$/, "");

/** `E2E_SPECS=a,b` (vindo de scripts/affected.mjs) roda só essas; sem ele, todas. */
const SELECTED = process.env.E2E_SPECS?.split(",").filter(Boolean);

function openTarget(specs: string[]): string {
  const name = specName(specs);
  const target = IMPACT[name]?.open;
  if (!target) throw new Error(`spec '${name}' sem entrada em e2e/impact.json`);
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
  specs: SELECTED ? SELECTED.map((n) => `./specs/${n}.e2e.ts`) : ["./specs/**/*.e2e.ts"],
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
    const clip = IMPACT[specName(specs)]?.clipboard;
    if (clip !== undefined) setClipboardText(clip);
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

  // Resultado por spec: scripts/affected.mjs grava as verdes em e2e/status.json.
  after: (result: number, _caps: unknown, specs: string[]) => {
    mkdirSync(RESULTS, { recursive: true });
    const spec = specName(specs);
    writeFileSync(resolve(RESULTS, `${spec}.json`), JSON.stringify({ spec, failures: result }));
  },

  afterSession: () => {
    tauriDriver?.kill();
    killApp();
    restoreSettings();
  },
};
