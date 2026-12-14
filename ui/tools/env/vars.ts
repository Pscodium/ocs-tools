// Lógica pura do ocs-env (testada em vars.test.ts).

export interface EnvVar {
  name: string;
  value: string;
  expanded: string;
}

export type Scope = "user" | "system";
export interface Row extends EnvVar {
  scope: Scope;
}

/** Junta usuário e sistema; o PATH do usuário é somado ao do sistema pelo Windows, os demais o usuário sobrepõe. */
export function merge(user: EnvVar[], system: EnvVar[]): Row[] {
  return [
    ...user.map((v) => ({ ...v, scope: "user" as const })),
    ...system.map((v) => ({ ...v, scope: "system" as const })),
  ].sort((a, b) => a.name.localeCompare(b.name, undefined, { sensitivity: "base" }) || (a.scope === "user" ? -1 : 1));
}

/** Busca no nome e no valor, sem diferenciar maiúsculas. Vazio = tudo. */
export function filter(rows: Row[], query: string, scope: Scope | "all" = "all"): Row[] {
  const q = query.trim().toLowerCase();
  return rows.filter(
    (r) =>
      (scope === "all" || r.scope === scope) &&
      (!q || r.name.toLowerCase().includes(q) || r.expanded.toLowerCase().includes(q)),
  );
}

/** Lista separada por `;` (PATH, PATHEXT, PSModulePath…): quebra em linhas, sem vazias. */
export function isList(v: EnvVar): boolean {
  return v.expanded.includes(";");
}

export function splitList(value: string): string[] {
  return value
    .split(";")
    .map((p) => p.trim())
    .filter(Boolean);
}

/** Entradas repetidas numa lista (comparação sem caixa e sem barra final, como o Windows faz). */
export function duplicates(items: string[]): Set<number> {
  const seen = new Map<string, number>();
  const dup = new Set<number>();
  items.forEach((item, i) => {
    const key = item.toLowerCase().replace(/[\\/]+$/, "");
    if (seen.has(key)) dup.add(i);
    else seen.set(key, i);
  });
  return dup;
}
