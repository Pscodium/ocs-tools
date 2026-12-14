// Geometria pura do snap (testada com node --test).

/** Retângulo normalizado entre dois pontos. */
export function rectFrom(a, b) {
  return { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(a.x - b.x), h: Math.abs(a.y - b.y) };
}

/** Pontas da cabeça da seta em `to`, vindo de `from`. */
export function arrowHead(from, to, size) {
  const angle = Math.atan2(to.y - from.y, to.x - from.x);
  const spread = Math.PI / 7;
  return [
    { x: to.x - size * Math.cos(angle - spread), y: to.y - size * Math.sin(angle - spread) },
    { x: to.x - size * Math.cos(angle + spread), y: to.y - size * Math.sin(angle + spread) },
  ];
}

/**
 * Posição da barra de ferramentas (px CSS): abaixo da área se couber, senão
 * acima, senão dentro (canto de baixo); sempre dentro da tela.
 */
export function barPosition(area, bar, screen, gap = 8) {
  let top = area.y + area.h + gap;
  if (top + bar.h > screen.h) top = area.y - bar.h - gap;
  if (top < 0) top = Math.max(0, area.y + area.h - bar.h - gap);
  const left = Math.min(Math.max(0, area.x + area.w - bar.w), screen.w - bar.w);
  return { left: Math.max(0, left), top };
}

/** Nome sugerido: `captura 2026-12-13 15-04-05.png`. */
export function fileName(date = new Date()) {
  const p = (n) => String(n).padStart(2, "0");
  return `captura ${date.getFullYear()}-${p(date.getMonth() + 1)}-${p(date.getDate())} ${p(date.getHours())}-${p(date.getMinutes())}-${p(date.getSeconds())}.png`;
}
