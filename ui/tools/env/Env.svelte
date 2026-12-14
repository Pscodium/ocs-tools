<script lang="ts">
  import { closeSelf, invoke } from "../../shared/tauri";
  import { duplicates, filter, isList, merge, splitList, type Row, type Scope, type EnvVar } from "./vars";

  let rows = $state<Row[]>([]);
  let error = $state("");
  let query = $state("");
  let scope = $state<Scope | "all">("all");
  let open = $state<string | null>(null);
  let status = $state("Clique para copiar · Esc fecha");

  const shown = $derived(filter(rows, query, scope));
  const keyOf = (r: Row) => `${r.scope}:${r.name}`;

  async function load() {
    try {
      const list = await invoke<{ user: EnvVar[]; system: EnvVar[] }>("env_list");
      rows = merge(list.user, list.system);
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  async function copy(text: string, what: string) {
    await invoke("clipboard_write_text", { text });
    status = `Copiado: ${what}`;
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") closeSelf();
  }

  load();
</script>

<svelte:window onkeydown={onKeydown} />

<main>
  <div class="bar">
    <!-- svelte-ignore a11y_autofocus -->
    <input data-testid="env-search" placeholder="Buscar por nome ou valor…" bind:value={query} autofocus spellcheck="false" />
    <div class="scopes" role="group">
      {#each [["all", "Todas"], ["user", "Usuário"], ["system", "Sistema"]] as [id, label] (id)}
        <button class:active={scope === id} data-testid="env-scope-{id}" onclick={() => (scope = id as Scope | "all")}>{label}</button>
      {/each}
    </div>
    <button title="Ler de novo" data-testid="env-reload" onclick={load}>↻</button>
  </div>

  {#if error}<p class="error" data-testid="env-error">{error}</p>{/if}

  <ul data-testid="env-list">
    {#each shown as r (keyOf(r))}
      <li data-testid="env-row" data-name={r.name.toLowerCase()} data-scope={r.scope}>
        <div class="row">
          <button class="name" title="Copiar nome" onclick={() => copy(r.name, r.name)}>{r.name}</button>
          <span class="badge">{r.scope === "user" ? "usuário" : "sistema"}</span>
          {#if isList(r)}
            <button
              class="toggle"
              data-testid="env-toggle"
              onclick={() => (open = open === keyOf(r) ? null : keyOf(r))}
              >{open === keyOf(r) ? "▾" : "▸"} {splitList(r.expanded).length} itens</button
            >
          {/if}
        </div>
        <button class="value" data-testid="env-value" title="Copiar valor" onclick={() => copy(r.expanded, `valor de ${r.name}`)}
          >{r.expanded}</button
        >
        {#if r.value !== r.expanded}<span class="raw" title="Como está gravado">{r.value}</span>{/if}
        {#if open === keyOf(r)}
          {@const items = splitList(r.expanded)}
          {@const dup = duplicates(items)}
          <ol data-testid="env-items">
            {#each items as item, i (i)}
              <li>
                <button class:dup={dup.has(i)} title={dup.has(i) ? "Repetido" : "Copiar"} onclick={() => copy(item, item)}>{item}</button>
              </li>
            {/each}
          </ol>
        {/if}
      </li>
    {:else}
      {#if !error}<li class="empty">Nenhuma variável encontrada.</li>{/if}
    {/each}
  </ul>
  <p class="hint" data-testid="env-status">{status}</p>
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 12px;
    gap: 8px;
  }
  .bar {
    display: flex;
    gap: 6px;
  }
  input {
    flex: 1;
    font: inherit;
    padding: 7px 10px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--fg);
    outline: none;
  }
  input:focus {
    border-color: var(--accent);
  }
  button {
    font: inherit;
    color: var(--fg);
    background: transparent;
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 4px 10px;
    cursor: pointer;
  }
  .scopes {
    display: flex;
    gap: 2px;
  }
  .active {
    border-color: var(--accent);
    color: var(--accent);
  }
  ul,
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  ul {
    flex: 1;
    overflow-y: auto;
  }
  ul > li {
    padding: 6px 4px;
    border-bottom: 1px solid var(--border);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name,
  .value,
  .toggle,
  ol button {
    border: 0;
    padding: 1px 4px;
    text-align: left;
  }
  .name {
    font-weight: 600;
  }
  .name:hover,
  .value:hover,
  ol button:hover {
    background: var(--selection);
  }
  .badge {
    font-size: 0.75rem;
    color: var(--fg-muted);
  }
  .toggle {
    margin-left: auto;
    font-size: 0.8rem;
    color: var(--accent);
  }
  .value,
  .raw,
  ol button {
    display: block;
    width: 100%;
    font: 0.85rem ui-monospace, "Cascadia Mono", monospace;
    word-break: break-all;
    white-space: pre-wrap;
  }
  .raw {
    padding: 0 4px;
    font-size: 0.75rem;
    color: var(--fg-muted);
  }
  ol {
    margin: 4px 0 0 12px;
    padding-left: 8px;
    border-left: 2px solid var(--border);
  }
  .dup {
    color: var(--danger);
    text-decoration: line-through;
  }
  .empty,
  .hint {
    color: var(--fg-muted);
    font-size: 0.8rem;
  }
  .hint {
    margin: 0;
  }
  .error {
    margin: 0;
    color: var(--danger);
  }
</style>
