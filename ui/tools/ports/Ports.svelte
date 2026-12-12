<script lang="ts">
  import { closeSelf, invoke } from "../../shared/tauri";
  import { filterEntries, formatEndpoint, type PortEntry } from "./filter";

  let entries = $state<PortEntry[]>([]);
  let query = $state("");
  let listeningOnly = $state(true);
  let loading = $state(false);
  let message = $state<{ kind: "error" | "ok"; text: string } | null>(null);
  /** PID aguardando o segundo clique de confirmação. */
  let confirming = $state<number | null>(null);

  const visible = $derived(filterEntries(entries, query, listeningOnly));

  async function refresh() {
    loading = true;
    try {
      entries = await invoke<PortEntry[]>("ports_list");
    } catch (e) {
      message = { kind: "error", text: String(e) };
    } finally {
      loading = false;
    }
  }

  async function kill(entry: PortEntry) {
    if (entry.pid === null) return;
    if (confirming !== entry.pid) {
      confirming = entry.pid;
      return;
    }
    confirming = null;
    try {
      await invoke("ports_kill", { pid: entry.pid });
      message = { kind: "ok", text: `${entry.process ?? "Processo"} (PID ${entry.pid}) encerrado.` };
    } catch (e) {
      message = { kind: "error", text: String(e) };
    }
    await refresh();
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      if (confirming !== null) confirming = null;
      else closeSelf();
    } else if (e.key === "F5" || (e.ctrlKey && e.key.toLowerCase() === "r")) {
      e.preventDefault();
      refresh();
    }
  }

  // Atualiza ao abrir e quando a janela volta ao foco. Sem timer: nada roda
  // enquanto a janela não está em uso (CLAUDE.md, ports).
  refresh();
</script>

<svelte:window onkeydown={onKeydown} onfocus={refresh} />

<main>
  <header>
    <!-- svelte-ignore a11y_autofocus -->
    <input
      data-testid="ports-filter"
      placeholder="Filtrar por porta, PID, processo ou endereço…"
      bind:value={query}
      autofocus
      spellcheck="false"
    />
    <label>
      <input type="checkbox" data-testid="ports-listening-only" bind:checked={listeningOnly} />
      Só portas abertas
    </label>
    <button data-testid="ports-refresh" onclick={refresh} disabled={loading} title="Atualizar (F5)">
      {loading ? "Atualizando…" : "Atualizar"}
    </button>
  </header>

  {#if message}
    <p class="message {message.kind}" data-testid="ports-message">
      <span>{message.text}</span>
      <button class="link" onclick={() => (message = null)} aria-label="Dispensar">×</button>
    </p>
  {/if}

  <div class="table">
    <table>
      <thead>
        <tr>
          <th>Proto</th>
          <th>Local</th>
          <th>Remoto</th>
          <th>Estado</th>
          <th class="num">PID</th>
          <th>Processo</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        <!-- Sem chave: o SO pode devolver sockets idênticos, e chave duplicada
             faz o Svelte abortar a renderização da lista inteira. -->
        {#each visible as e}
          <tr data-testid="ports-row" data-port={e.localPort} data-pid={e.pid}>
            <td class="muted">{e.protocol.toUpperCase()}</td>
            <td class="mono">{formatEndpoint(e.localAddress, e.localPort)}</td>
            <td class="mono muted">
              {e.remoteAddress && e.remotePort !== null ? formatEndpoint(e.remoteAddress, e.remotePort) : ""}
            </td>
            <td class="muted">{e.state ?? ""}</td>
            <td class="num mono">{e.pid ?? ""}</td>
            <td>{e.process ?? ""}</td>
            <td class="actions">
              {#if e.pid !== null}
                <button
                  data-testid="ports-kill"
                  class:danger={confirming === e.pid}
                  onclick={() => kill(e)}
                >
                  {confirming === e.pid ? "Confirmar?" : "Encerrar"}
                </button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if !loading && visible.length === 0}
      <p class="empty" data-testid="ports-empty">Nenhuma porta encontrada.</p>
    {/if}
  </div>

  <footer class="muted" data-testid="ports-count">{visible.length} de {entries.length}</footer>
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
    user-select: text;
  }
  header {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 10px 12px;
    border-bottom: 1px solid var(--border);
  }
  header input:not([type]) {
    flex: 1;
    font: inherit;
    padding: 7px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    color: var(--fg);
    outline: none;
  }
  header input:not([type]):focus {
    border-color: var(--accent);
  }
  label {
    display: flex;
    gap: 6px;
    align-items: center;
    white-space: nowrap;
  }
  button {
    font: inherit;
    padding: 5px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    color: var(--fg);
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    border-color: var(--accent);
  }
  button.danger {
    border-color: var(--danger);
    color: var(--danger);
  }
  button.link {
    border: 0;
    padding: 0 4px;
  }
  .message {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin: 0;
    padding: 8px 12px;
    border-bottom: 1px solid var(--border);
  }
  .message.error {
    color: var(--danger);
  }
  .message.ok {
    color: var(--accent);
  }
  .table {
    flex: 1;
    overflow: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    position: sticky;
    top: 0;
    background: var(--bg);
    text-align: left;
    font-weight: 500;
    color: var(--fg-muted);
    padding: 6px 10px;
    border-bottom: 1px solid var(--border);
  }
  td {
    padding: 5px 10px;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
  }
  tr:hover td {
    background: var(--selection);
  }
  .num {
    text-align: right;
  }
  .mono {
    font-family: ui-monospace, "Cascadia Mono", Consolas, monospace;
    font-size: 0.92em;
  }
  .muted {
    color: var(--fg-muted);
  }
  .actions {
    text-align: right;
  }
  .empty {
    text-align: center;
    color: var(--fg-muted);
  }
  footer {
    padding: 6px 12px;
    border-top: 1px solid var(--border);
    font-size: 0.85rem;
  }
</style>
