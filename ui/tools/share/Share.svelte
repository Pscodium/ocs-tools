<!--
  ocs-share: arraste arquivos (ou escolha) → servidor local + QR code.
  O servidor só existe com arquivo na lista; fechar a janela derruba tudo.
-->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { closeSelf, invoke } from "../../shared/tauri";
  import { countdown, humanSize } from "./format";

  interface NetInterface {
    name: string;
    ip: string;
    recommended: boolean;
  }
  interface ShareState {
    files: { name: string; size: number }[];
    interfaces: NetInterface[];
    selectedIp: string | null;
    url: string | null;
    qrSvg: string | null;
    expiresInSecs: number | null;
    downloads: number;
    expired: boolean;
  }

  let share = $state<ShareState | null>(null);
  let error = $state("");
  let copied = $state(false);
  let remaining = $state(0);
  let tick: ReturnType<typeof setInterval> | undefined;

  async function refresh() {
    try {
      share = await invoke<ShareState>("share_state");
      remaining = share.expiresInSecs ?? 0;
      // Contagem só com o servidor no ar e a janela aberta; nada em background.
      clearInterval(tick);
      tick = share.url ? setInterval(() => (remaining = Math.max(0, remaining - 1)), 1000) : undefined;
    } catch (e) {
      error = String(e);
    }
  }

  async function call(cmd: string, args?: Record<string, unknown>) {
    error = "";
    try {
      await invoke(cmd, args);
    } catch (e) {
      error = String(e);
    }
    await refresh();
  }

  async function copyUrl() {
    if (!share?.url) return;
    await invoke("clipboard_write_text", { text: share.url }).catch((e) => (error = String(e)));
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  const unlisten = listen("share-changed", refresh);
  onDestroy(() => {
    clearInterval(tick);
    unlisten.then((f) => f());
  });
  refresh();

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") closeSelf();
  }
</script>

<svelte:window onkeydown={onKeydown} />

<main>
  {#if !share || share.files.length === 0}
    <section class="drop" data-testid="share-empty">
      <p class="big">Arraste arquivos para cá</p>
      <p class="muted">ou</p>
      <button class="primary" data-testid="share-pick" onclick={() => call("share_pick_files")}>Escolher arquivos</button>
      {#if share?.expired}
        <p class="muted" data-testid="share-expired">O tempo acabou e o compartilhamento foi encerrado.</p>
      {/if}
      <p class="muted small">
        O servidor só fica no ar enquanto houver arquivo aqui. Na primeira vez o Windows pode pedir permissão no firewall:
        permita em redes privadas.
      </p>
    </section>
  {:else}
    <section class="qr">
      {#if share.qrSvg}
        <div class="code" data-testid="share-qr">{@html share.qrSvg}</div>
      {/if}
      {#if share.url}
        <div class="url">
          <code data-testid="share-url">{share.url}</code>
          <button onclick={copyUrl}>{copied ? "Copiado" : "Copiar"}</button>
        </div>
      {:else}
        <p class="error">Nenhuma rede local encontrada. Conecte-se ao Wi-Fi ou cabo.</p>
      {/if}
      <div class="row">
        <label>
          Rede
          <select
            data-testid="share-interface"
            value={share.selectedIp}
            onchange={(e) => call("share_select_interface", { ip: e.currentTarget.value })}
          >
            {#each share.interfaces as i (i.ip)}
              <option value={i.ip}>{i.name} — {i.ip}{i.recommended ? "" : " (VPN/virtual?)"}</option>
            {/each}
          </select>
        </label>
      </div>
      <p class="muted small" data-testid="share-status">
        Expira em {countdown(remaining)}
        <button class="link" onclick={() => call("share_extend")}>renovar</button>
        · {share.downloads} download{share.downloads === 1 ? "" : "s"}
      </p>
    </section>

    <ul data-testid="share-files">
      {#each share.files as f, i (f.name + i)}
        <li data-testid="share-file">
          <span class="name" title={f.name}>{f.name}</span>
          <span class="muted">{humanSize(f.size)}</span>
          <button class="link" aria-label="Remover {f.name}" onclick={() => call("share_remove", { index: i })}>✕</button>
        </li>
      {/each}
    </ul>

    <footer>
      <button onclick={() => call("share_pick_files")}>Adicionar</button>
      <button class="danger" data-testid="share-stop" onclick={() => call("share_stop")}>Parar compartilhamento</button>
    </footer>
  {/if}

  {#if error}<p class="error" data-testid="share-error">{error}</p>{/if}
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
  footer {
    display: flex;
    justify-content: space-between;
    margin-top: auto;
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
  .danger {
    color: var(--danger);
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
