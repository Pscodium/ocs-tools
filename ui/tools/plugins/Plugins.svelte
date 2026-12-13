<!-- Janela Plugins: lista, instala (o app confirma as permissões num diálogo nativo) e remove. -->
<script lang="ts">
  import { closeSelf, invoke } from "../../shared/tauri";

  interface PluginInfo {
    id: string;
    name: string;
    version: string;
    description: string;
    commands: string[];
    permissions: { id: string; label: string }[];
  }
  interface PluginList {
    plugins: PluginInfo[];
    errors: string[];
    dir: string;
  }

  let list = $state<PluginList | null>(null);
  let message = $state<{ kind: "ok" | "error"; text: string } | null>(null);
  let busy = $state(false);
  /** Id aguardando o segundo clique em "Remover". */
  let confirming = $state<string | null>(null);

  async function refresh() {
    try {
      list = await invoke<PluginList>("plugins_list");
    } catch (e) {
      message = { kind: "error", text: String(e) };
    }
  }

  async function installFrom(kind: "folder" | "zip") {
    busy = true;
    message = null;
    try {
      const done = await invoke<PluginInfo | null>("plugins_install", { kind });
      if (done) message = { kind: "ok", text: `${done.name} ${done.version} instalado. Já aparece na paleta.` };
    } catch (e) {
      message = { kind: "error", text: String(e) };
    } finally {
      busy = false;
    }
    await refresh();
  }

  async function remove(p: PluginInfo) {
    if (confirming !== p.id) {
      confirming = p.id;
      return;
    }
    confirming = null;
    try {
      await invoke("plugins_uninstall", { id: p.id });
      message = { kind: "ok", text: `${p.name} removido.` };
    } catch (e) {
      message = { kind: "error", text: String(e) };
    }
    await refresh();
  }

  refresh();
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") confirming !== null ? (confirming = null) : closeSelf();
  }}
  onfocus={refresh}
/>

<main>
  <header>
    <h1>Plugins</h1>
    <div class="actions">
      <button class="primary" data-testid="plugins-install-folder" disabled={busy} onclick={() => installFrom("folder")}>
        Instalar de uma pasta…
      </button>
      <button disabled={busy} onclick={() => installFrom("zip")}>Instalar .zip…</button>
      <button onclick={() => invoke("plugins_open_folder").catch((e) => (message = { kind: "error", text: String(e) }))}>
        Abrir pasta
      </button>
    </div>
  </header>

  {#if message}
    <p class="message {message.kind}" data-testid="plugins-message">{message.text}</p>
  {/if}

  {#if list && list.plugins.length === 0}
    <p class="empty" data-testid="plugins-empty">
      Nenhum plugin instalado. Um plugin é uma pasta com <code>manifest.json</code> e <code>index.html</code>; veja o
      exemplo em <code>plugins-examples/</code> e o guia em <code>docs/plugins.md</code>.
    </p>
  {/if}

  <ul>
    {#each list?.plugins ?? [] as p (p.id)}
      <li data-testid="plugin-item" data-id={p.id}>
        <div class="head">
          <strong>{p.name}</strong>
          <span class="muted">{p.version} · {p.id}</span>
          <button
            class="danger"
            data-testid="plugin-remove"
            onclick={() => remove(p)}
          >
            {confirming === p.id ? "Confirmar?" : "Remover"}
          </button>
        </div>
        {#if p.description}<p class="desc">{p.description}</p>{/if}
        <p class="muted small">Comandos: {p.commands.join(" · ")}</p>
        <div class="perms">
          {#each p.permissions as perm (perm.id)}
            <span class="chip" title={perm.id}>{perm.label}</span>
          {:else}
            <span class="chip">Sem permissões</span>
          {/each}
        </div>
      </li>
    {/each}
  </ul>

  {#if list?.errors.length}
    <section class="errors">
      <h2>Não carregados</h2>
      {#each list.errors as err (err)}<p>{err}</p>{/each}
    </section>
  {/if}

  {#if list}<footer class="muted small">Pasta: <code>{list.dir}</code></footer>{/if}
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
  header {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h1 {
    font-size: 1.1rem;
    margin: 0;
  }
  h2 {
    font-size: 0.9rem;
    margin: 0 0 4px;
  }
  .actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  li {
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 10px 12px;
  }
  .head {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }
  .head button {
    margin-left: auto;
  }
  .desc {
    margin: 6px 0 2px;
  }
  .muted {
    color: var(--fg-muted);
  }
  .small {
    font-size: 0.8rem;
    margin: 2px 0;
  }
  .perms {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 6px;
  }
  .chip {
    font-size: 0.75rem;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
  }
  .empty {
    color: var(--fg-muted);
  }
  code {
    font: 0.8rem ui-monospace, "Cascadia Mono", monospace;
    user-select: text;
  }
  .message {
    margin: 0;
    font-size: 0.85rem;
  }
  .message.error,
  .errors p {
    color: var(--danger);
  }
  .errors p {
    margin: 2px 0;
    font-size: 0.8rem;
  }
  footer {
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
  button:hover:not(:disabled) {
    border-color: var(--accent);
  }
  button:disabled {
    opacity: 0.5;
  }
  .primary {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  .danger {
    color: var(--danger);
  }
</style>
