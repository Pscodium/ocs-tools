// Seleção da prateleira. Sem dependências: testado com node --test.

/** Arrastar um item selecionado leva a seleção inteira; senão, só ele. */
export function dragIndices(selected: ReadonlySet<number>, index: number): number[] {
  return selected.has(index) ? [...selected].sort((a, b) => a - b) : [index];
}

/** Clique simples seleciona só o item; Ctrl alterna; Shift estende do último. */
export function clickSelect(
  selected: ReadonlySet<number>,
  index: number,
  anchor: number | null,
  mods: { ctrl: boolean; shift: boolean },
): Set<number> {
  if (mods.shift && anchor !== null) {
    const [a, b] = anchor < index ? [anchor, index] : [index, anchor];
    return new Set(Array.from({ length: b - a + 1 }, (_, i) => a + i));
  }
  if (mods.ctrl) {
    const next = new Set(selected);
    if (!next.delete(index)) next.add(index);
    return next;
  }
  return new Set([index]);
}
