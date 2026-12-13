<!--
  ocs-receive: servidor local + QR code; o celular abre a página e envia
  arquivos, que caem na pasta escolhida. Fechar a janela derruba o servidor.
-->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { closeSelf, invoke } from "../../shared/tauri";
  import { countdown, humanSize } from "../share/format";

  interface NetInterface {
    name: string;
    ip: string;
    recommended: boolean;
  }
  interface ReceiveState {
    url: string | null;
    qrSvg: string | null;
    interfaces: NetInterface[];
    selectedIp: string | null;
    expiresInSecs: number | null;
    folder: string;
    received: { name: string; size: number }[];
    expired: boolean;
  }

  let rs = $state<ReceiveState | null>(null);
  let error = $state("");
  let copied = $state(false);
  let remaining = $state(0);
  let tick: ReturnType<typeof setInterval> | undefined;

  function apply(s: ReceiveState) {
    rs = s;
    remaining = s.expiresInSecs ?? 0;
    // Contagem só com o servidor no ar e a janela aberta; nada em background.
    clearInterval(tick);
    tick = s.url ? setInterval(() => (remaining = Math.max(0, remaining - 1)), 1000) : undefined;
  }

  async function run(cmd: string, args?: Record<string, unknown>) {
    error = "";
    try {
      await invoke(cmd, args);
    } catch (e) {
      error = String(e);
    }
    await refresh();
  }

  async function refresh() {
    try {
      apply(await invoke<ReceiveState>("receive_state"));
    } catch (e) {
      error = String(e);
    }
  }

  async function start() {
    error = "";
    try {
      apply(await invoke<ReceiveState>("receive_start"));
    } catch (e) {
      error = String(e);
    }
  }

  async function copyUrl() {
    if (!rs?.url) return;
    await invoke("clipboard_write_text", { text: rs.url }).catch((e) => (error = String(e)));
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  const unlisten = listen("receive-changed", refresh);
  onDestroy(() => {
    clearInterval(tick);
    unlisten.then((f) => f());
  });
  start();
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && closeSelf()} />

<main>
  {#if rs?.expired}
    <section class="drop" data-testid="receive-expired">
      <p class="big">O tempo acabou</p>
      <p class="muted">O servidor foi desligado.</p>
      <button class="primary" onclick={start}>Receber de novo</button>
    </section>
  {:else if rs}
    <section class="qr">
      <p class="muted small">Aponte a câmera do celular, escolha os arquivos e envie.</p>
      {#if rs.qrSvg}
        <div class="code" data-testid="receive-qr">{@html rs.qrSvg}</div>
      {/if}
      {#if rs.url}
        <div class="url">
          <code data-testid="receive-url">{rs.url}</code>
          <button onclick={copyUrl}>{copied ? "Copiado" : "Copiar"}</button>
        </div>
      {:else}
        <p class="error">Nenhuma rede local encontrada. Conecte-se ao Wi-Fi ou cabo.</p>
      {/if}
      <div class="row">
        <label>
          Rede
          <select
            value={rs.selectedIp}
            onchange={(e) => run("receive_select_interface", { ip: e.currentTarget.value })}
          >
            {#each rs.interfaces as i (i.ip)}
              <option value={i.ip}>{i.name} — {i.ip}{i.recommended ? "" : " (VPN/virtual?)"}</option>
            {/each}
          </select>
        </label>
      </div>
      <p class="muted small" data-testid="receive-status">
        Expira em {countdown(remaining)}
        <button class="link" onclick={() => run("receive_extend")}>renovar</button>
      </p>
    </section>

    <div class="folder">
      <span class="muted small">Salvando em</span>
      <code title={rs.folder} data-testid="receive-folder">{rs.folder}</code>
      <button class="link" onclick={() => run("receive_pick_folder")}>trocar</button>
      <button class="link" onclick={() => run("receive_open_folder")}>abrir</button>
    </div>

    {#if rs.received.length}
      <ul data-testid="receive-files">
        {#each rs.received as f, i (f.name + i)}
          <li data-testid="receive-file">
            <span class="name" title={f.name}>{f.name}</span>
            <span class="muted">{humanSize(f.size)}</span>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted small" data-testid="receive-waiting">Aguardando arquivos… Na primeira vez o Windows pode pedir permissão no firewall: permita em redes privadas.</p>
    {/if}
  {/if}

  {#if error}<p class="error" data-testid="receive-error">{error}</p>{/if}
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: 12px;
    height: 100vh;
    padding: 16px;
    overflow-y: auto;
  }
  .folder {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
  }
  .folder code {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .drop {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    border: 2px dashed var(--border);
    border-radius: 12px;
    padding: 24px;
    text-align: center;
  }
  .big {
    font-size: 1.2rem;
    margin: 0;
  }
  .muted {
    color: var(--fg-muted);
    margin: 0;
  }
  .small {
    font-size: 0.8rem;
  }
  .qr {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
  }
  .code :global(svg) {
    display: block;
    width: 220px;
    height: 220px;
    border-radius: 8px;
  }
  .url {
    display: flex;
    gap: 8px;
    align-items: center;
    max-width: 100%;
  }
  code {
    font: 0.8rem ui-monospace, "Cascadia Mono", monospace;
    user-select: text;
    word-break: break-all;
  }
  .row label {
    display: flex;
    gap: 8px;
    align-items: center;
    font-size: 0.85rem;
  }
  select {
    font: inherit;
    background: var(--bg);
    color: var(--fg);
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 3px 6px;
    max-width: 340px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    border-top: 1px solid var(--border);
  }
  li {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 8px 4px;
    border-bottom: 1px solid var(--border);
  }
  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button {
    font: inherit;
    font-size: 0.85rem;
    padding: 5px 12px;
    border-radius: 5px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--fg);
  }
  button:hover {
    border-color: var(--accent);
  }
  .primary {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  .link {
    border: 0;
    padding: 0 4px;
    color: var(--accent);
    background: none;
  }
  .error {
    color: var(--danger);
    font-size: 0.85rem;
    margin: 0;
  }
</style>
