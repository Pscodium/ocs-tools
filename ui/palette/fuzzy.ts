// Busca fuzzy simples: subsequência com bônus para início de palavra e letras
// consecutivas. Ignora acentos e maiúsculas ("atualizacoes" acha "Atualizações").
// O registry é pequeno: roda no frontend a cada tecla, sem IPC.

export interface Searchable {
  title: string;
  subtitle: string;
}

const WORD_SEPARATOR = /[\s\-_./]/;

export function normalize(text: string): string {
  return text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

/** Pontuação de `query` em `text`, ou `null` se não casar. Query vazia = 0. */
export function score(query: string, text: string): number | null {
  const q = normalize(query).replace(/\s+/g, "");
  if (!q) return 0;
  const t = normalize(text);

  let from = 0;
  let prev = -2;
  let total = 0;
  for (const ch of q) {
    const idx = t.indexOf(ch, from);
    if (idx === -1) return null;
    total += 1;
    if (idx === prev + 1) total += 4;
    if (idx === 0 || WORD_SEPARATOR.test(t[idx - 1])) total += 6;
    total -= Math.min(idx - from, 5) * 0.2;
    prev = idx;
    from = idx + 1;
  }
  if (t.startsWith(q)) total += 10;
  return total;
}

/** Filtra e ordena (maior pontuação primeiro; empate mantém a ordem original). */
export function search<T extends Searchable>(items: T[], query: string): T[] {
  if (!query.trim()) return items;
  return items
    .map((item, index) => {
      const byTitle = score(query, item.title);
      const bySubtitle = score(query, item.subtitle);
      const best = Math.max(byTitle ?? -Infinity, bySubtitle === null ? -Infinity : bySubtitle * 0.5);
      return { item, index, best };
    })
    .filter((r) => r.best > -Infinity)
    .sort((a, b) => b.best - a.best || a.index - b.index)
    .map((r) => r.item);
}
