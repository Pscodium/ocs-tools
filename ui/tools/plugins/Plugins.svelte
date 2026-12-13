<!-- Janela Plugins: loja oficial, instalados (plugins + embutidas) e instalação local. O app confirma as permissões num diálogo nativo. -->
<script lang="ts">
  import { closeSelf, invoke } from "../../shared/tauri";

  interface Permission {
    id: string;
    label: string;
  }
  interface PluginInfo {
    id: string;
    name: string;
    version: string;
    description: string;
    commands: string[];
    permissions: Permission[];
    official: boolean;
  }
  interface PluginList {
    plugins: PluginInfo[];
    builtins: PluginInfo[];
    errors: string[];
    dir: string;
  }
  interface StoreItem {
    id: string;
    name: string;
    version: string;
    description: string;
    commands: string[];
    permissions: Permission[];
    size: number;
    installed: string | null;
    compatible: boolean;
    minAppVersion: string | null;
  }
  type Tab = "store" | "installed" | "local";

  let tab = $state<Tab>("store");
  let list = $state<PluginList | null>(null);
  let store = $state<StoreItem[] | null>(null);
  let storeError = $state<string | null>(null);
  let query = $state("");
  let message = $state<{ kind: "ok" | "error"; text: string } | null>(null);
  let busy = $state<string | null>(null);
  /** Id aguardando o segundo clique em "Remover". */
  let confirming = $state<string | null>(null);

  const filtered = $derived(
    (store ?? []).filter((p) => {
      const q = query.trim().toLowerCase();
      return !q || `${p.name} ${p.description} ${p.commands.join(" ")}`.toLowerCase().includes(q);
    }),
  );

  async function refresh() {
    try {
      list = await invoke<PluginList>("plugins_list");
    } catch (e) {
      message = { kind: "error", text: String(e) };
    }
  }

  /** Catálogo só é baixado com a janela aberta (ADR 0015); nada fica em cache fora dela. */
  async function loadStore() {
    storeError = null;
    store = null;
    try {
      store = await invoke<StoreItem[]>("store_catalog");
    } catch (e) {
      storeError = String(e);
    }
  }

  function done(p: PluginInfo | null) {
    if (p) message = { kind: "ok", text: `${p.name} ${p.version} instalado. Já aparece na paleta.` };
  }

  async function installStore(p: StoreItem) {
    busy = p.id;
    message = null;
    try {
      done(await invoke<PluginInfo | null>("store_install", { id: p.id }));
    } catch (e) {
      message = { kind: "error", text: String(e) };
    } finally {
      busy = null;
    }
    await Promise.all([refresh(), loadStore()]);
  }

  async function installFrom(kind: "folder" | "zip") {
    busy = kind;
    message = null;
    try {
      done(await invoke<PluginInfo | null>("plugins_install", { kind }));
    } catch (e) {
      message = { kind: "error", text: String(e) };
    } finally {
      busy = null;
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
    if (store) await loadStore();
  }

  function kb(bytes: number) {
    return bytes < 1024 * 1024 ? `${Math.max(1, Math.round(bytes / 1024))} KB` : `${(bytes / 1048576).toFixed(1)} MB`;
  }

  refresh();
  loadStore();
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") confirming !== null ? (confirming = null) : closeSelf();
  }}
  onfocus={refresh}
/>

{#snippet perms(list: Permission[])}
  <div class="perms">
    {#each list as perm (perm.id)}
      <span class="chip" title={perm.id}>{perm.label}</span>
    {:else}
      <span class="chip">Sem permissões</span>
    {/each}
  </div>
{/snippet}

<main>
  <header>
    <h1>Plugins</h1>
    <nav>
      <button class:active={tab === "store"} data-testid="tab-store" onclick={() => (tab = "store")}>Loja</button>
      <button class:active={tab === "installed"} data-testid="tab-installed" onclick={() => (tab = "installed")}>
        Instalados{#if list}&nbsp;<span class="count">{list.plugins.length}</span>{/if}
      </button>
      <button class:active={tab === "local"} data-testid="tab-local" onclick={() => (tab = "local")}>Local</button>
    </nav>
  </header>

  {#if message}
    <p class="message {message.kind}" data-testid="plugins-message">{message.text}</p>
  {/if}

  {#if tab === "store"}
    <input class="search" type="search" placeholder="Buscar plugins oficiais…" bind:value={query} data-testid="store-search" />
    {#if storeError}
      <div class="empty" data-testid="store-error">
        <p>Não foi possível carregar a loja.</p>
        <p class="small">{storeError}</p>
        <button onclick={loadStore}>Tentar de novo</button>
      </div>
    {:else if !store}
      <p class="empty">Carregando catálogo…</p>
    {:else if filtered.length === 0}
      <p class="empty" data-testid="store-empty">{store.length ? "Nada encontrado." : "Nenhum plugin oficial publicado ainda."}</p>
    {:else}
      <ul>
        {#each filtered as p (p.id)}
          <li data-testid="store-item" data-id={p.id}>
            <div class="head">
              <strong>{p.name}</strong>
              <span class="badge official">Oficial</span>
              <span class="muted">{p.version} · {kb(p.size)}</span>
              {#if !p.compatible}
                <button disabled title="Atualize o OCS Tools">Requer {p.minAppVersion}</button>
              {:else if p.installed === p.version}
                <button disabled data-testid="store-installed">Instalado</button>
              {:else}
                <button class="primary" data-testid="store-install" disabled={busy !== null} onclick={() => installStore(p)}>
                  {busy === p.id ? "Instalando…" : p.installed ? `Atualizar (${p.installed} → ${p.version})` : "Instalar"}
                </button>
              {/if}
            </div>
            {#if p.description}<p class="desc">{p.description}</p>{/if}
            <p class="muted small">Comandos: {p.commands.join(" · ")}</p>
            {@render perms(p.permissions)}
          </li>
        {/each}
      </ul>
    {/if}
    <footer class="muted small">Plugins oficiais e gratuitos, assinados pelo OCS Tools. A loja só é consultada com esta janela aberta.</footer>
  {:else if tab === "installed"}
    {#if list && list.plugins.length === 0}
      <p class="empty" data-testid="plugins-empty">Nenhum plugin instalado. Veja a aba <strong>Loja</strong>.</p>
    {/if}
    <ul>
      {#each list?.plugins ?? [] as p (p.id)}
        <li data-testid="plugin-item" data-id={p.id}>
          <div class="head">
            <strong>{p.name}</strong>
            <span class="badge" class:official={p.official}>{p.official ? "Oficial" : "Externo"}</span>
            <span class="muted">{p.version} · {p.id}</span>
            <button class="danger" data-testid="plugin-remove" onclick={() => remove(p)}>
              {confirming === p.id ? "Confirmar?" : "Remover"}
            </button>
          </div>
          {#if p.description}<p class="desc">{p.description}</p>{/if}
          <p class="muted small">Comandos: {p.commands.join(" · ")}</p>
          {@render perms(p.permissions)}
        </li>
      {/each}
    </ul>
    {#if list?.builtins.length}
      <h2>Embutidas no app</h2>
      <ul>
        {#each list.builtins as p (p.id)}
          <li class="builtin" data-testid="builtin-item" data-id={p.id}>
            <div class="head">
              <strong>{p.name}</strong>
              <span class="badge">Embutida</span>
              <span class="muted">{p.version}</span>
            </div>
            {#if p.description}<p class="desc">{p.description}</p>{/if}
          </li>
        {/each}
      </ul>
    {/if}
  {:else}
    <p class="muted">
      Plugins externos (de terceiros ou seus) não passam pela revisão da loja. Instale só o que você confia: o app mostra
      as permissões antes de copiar. Um plugin é uma pasta com <code>manifest.json</code> e <code>index.html</code>; veja
      <code>plugins-examples/</code> e <code>docs/plugins.md</code>.
    </p>
    <div class="actions">
      <button class="primary" data-testid="plugins-install-folder" disabled={busy !== null} onclick={() => installFrom("folder")}>
        Instalar de uma pasta…
      </button>
      <button disabled={busy !== null} onclick={() => installFrom("zip")}>Instalar .zip…</button>
      <button onclick={() => invoke("plugins_open_folder").catch((e) => (message = { kind: "error", text: String(e) }))}>
        Abrir pasta
      </button>
    </div>
    {#if list?.errors.length}
      <section class="errors">
        <h2>Não carregados</h2>
        {#each list.errors as err (err)}<p>{err}</p>{/each}
      </section>
    {/if}
    {#if list}<footer class="muted small">Pasta: <code>{list.dir}</code></footer>{/if}
  {/if}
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
  nav {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--border);
  }
  nav button {
    border: none;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    padding: 6px 12px;
  }
  nav button.active {
    border-bottom-color: var(--accent);
    color: var(--accent);
  }
  .count {
    font-size: 0.75rem;
    color: var(--fg-muted);
  }
  .search {
    font: inherit;
    padding: 6px 10px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--fg);
  }
  .badge {
    font-size: 0.7rem;
    padding: 1px 6px;
    border-radius: 4px;
    border: 1px solid var(--border);
    color: var(--fg-muted);
  }
  .badge.official {
    border-color: var(--accent);
    color: var(--accent);
  }
  .builtin {
    opacity: 0.85;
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
