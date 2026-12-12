import { spawn, type ChildProcess } from "node:child_process";
import { createConnection } from "node:net";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { APP_PATH, killApp } from "./helpers/app.ts";

const PORT = 4444;
const tauriDriverPath = resolve(homedir(), ".cargo/bin/tauri-driver.exe");
const nativeDriverPath = resolve(import.meta.dirname, ".bin/msedgedriver.exe");

let tauriDriver: ChildProcess | undefined;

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
      // O app sobe sem janela (só tray); `--open=palette` cria a webview que o driver controla.
      "tauri:options": { application: APP_PATH, args: ["--open=palette"] },
    } as WebdriverIO.Capabilities,
  ],
  logLevel: "warn",
  framework: "mocha",
  reporters: ["spec"],
  mochaOpts: { ui: "bdd", timeout: 60_000 },
  waitforTimeout: 10_000,

  beforeSession: async () => {
    killApp();
    tauriDriver = spawn(tauriDriverPath, ["--native-driver", nativeDriverPath], {
      stdio: ["ignore", "inherit", "inherit"],
    });
    await waitForPort(PORT);
  },

  afterSession: () => {
    tauriDriver?.kill();
    killApp();
  },
};
