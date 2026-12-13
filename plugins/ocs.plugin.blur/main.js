// Plugin oficial "Print com desfoque" (overlay). 1) Arrasta para escolher a
// área do print. 2) Arrasta dentro dela sobre o que esconder (desfoque ou
// pixelização). 3) Enter copia a imagem; Esc cancela. O frame congelado
// vem do app (screen:capture) e é liberado quando a janela fecha.
import ocs from "/__sdk/ocs.js";

const $ = (id) => document.getElementById(id);
const canvas = $("screen");
const ctx = canvas.getContext("2d");

const frame = await ocs.screen.frame();
const original = new ImageData(frame.data, frame.width, frame.height);
canvas.width = frame.width;
canvas.height = frame.height;
ctx.putImageData(original, 0, 0);
const scale = frame.width / innerWidth; // px do frame por px CSS

let mode = (await ocs.storage.get("mode")) === "blur" ? "blur" : "pixel";
let area = null; // retângulo do print, em px do frame
const marks = []; // tarjas aplicadas, em px do frame
let start = null;

function rect(a, b) {
  const x = Math.min(a.x, b.x);
  const y = Math.min(a.y, b.y);
  return { x, y, w: Math.abs(a.x - b.x), h: Math.abs(a.y - b.y) };
}

function clampToArea(r) {
  const x = Math.max(r.x, area.x);
  const y = Math.max(r.y, area.y);
  const w = Math.min(r.x + r.w, area.x + area.w) - x;
  const h = Math.min(r.y + r.h, area.y + area.h) - y;
  return w > 0 && h > 0 ? { x, y, w, h } : null;
}

function place(el, r) {
  el.hidden = !r;
  if (!r) return;
  Object.assign(el.style, {
    left: `${r.x / scale}px`,
    top: `${r.y / scale}px`,
    width: `${r.w / scale}px`,
    height: `${r.h / scale}px`,
  });
}

/** Aplica uma tarja no canvas a partir do frame original. */
function apply(r, how) {
  const { x, y, w, h } = r;
  ctx.save();
  ctx.beginPath();
  ctx.rect(x, y, w, h);
  ctx.clip();
  if (how === "pixel") {
    // Blocos proporcionais ao tamanho: texto some mesmo em áreas pequenas.
    const block = Math.max(8, Math.round(Math.min(w, h) / 4));
    const tw = Math.max(1, Math.ceil(w / block));
    const th = Math.max(1, Math.ceil(h / block));
    const tmp = new OffscreenCanvas(tw, th);
    const t = tmp.getContext("2d");
    t.imageSmoothingEnabled = true;
    t.drawImage(canvas, x, y, w, h, 0, 0, tw, th);
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(tmp, 0, 0, tw, th, x, y, tw * block, th * block);
  } else {
    // Desfoque forte; a margem evita borda nítida dentro da tarja.
    const m = 24;
    ctx.filter = `blur(${Math.max(10, Math.round(Math.min(w, h) / 6))}px)`;
    ctx.drawImage(canvas, x - m, y - m, w + 2 * m, h + 2 * m, x - m, y - m, w + 2 * m, h + 2 * m);
  }
  ctx.restore();
}

function redraw() {
  ctx.putImageData(original, 0, 0);
  for (const m of marks) apply(m.r, m.how);
}

function ui() {
  $("mode").textContent = mode === "pixel" ? "Pixelizar (P)" : "Desfocar (P)";
  $("tools").hidden = !area;
  $("hint").textContent = area
    ? "Arraste sobre o que esconder · Ctrl+Z desfaz · Esc cancela"
    : "Arraste para escolher a área do print · Esc cancela";
  $("shade").classList.toggle("full", !area);
  place($("area"), area);
}

async function copy() {
  if (!area) return;
  const { x, y, w, h } = area;
  const out = ctx.getImageData(x, y, w, h);
  try {
    await ocs.clipboard.writeImage(out);
    await ocs.done();
  } catch (e) {
    $("hint").textContent = String(e);
  }
}

addEventListener("pointerdown", (e) => {
  if (e.button === 2) return ocs.done();
  if (e.button !== 0 || e.target.closest("#bar")) return;
  start = { x: e.clientX * scale, y: e.clientY * scale };
  document.documentElement.setPointerCapture?.(e.pointerId);
});
addEventListener("pointermove", (e) => {
  if (!start) return;
  const r = rect(start, { x: e.clientX * scale, y: e.clientY * scale });
  place($("box"), area ? clampToArea(r) : r);
  if (!area) place($("area"), r);
});
addEventListener("pointerup", (e) => {
  if (!start) return;
  const r = rect(start, { x: e.clientX * scale, y: e.clientY * scale });
  start = null;
  place($("box"), null);
  if (r.w < 4 || r.h < 4) return ui();
  if (!area) {
    area = { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.w), h: Math.round(r.h) };
  } else {
    const c = clampToArea(r);
    if (c) {
      marks.push({ r: c, how: mode });
      apply(c, mode);
    }
  }
  ui();
});
addEventListener("contextmenu", (e) => e.preventDefault());
addEventListener("keydown", (e) => {
  if (e.key === "Escape") ocs.done();
  else if (e.key === "Enter") copy();
  else if (e.key.toLowerCase() === "p") $("mode").click();
  else if (e.key.toLowerCase() === "z" && e.ctrlKey && marks.length) {
    marks.pop();
    redraw();
  }
});
$("mode").onclick = () => {
  mode = mode === "pixel" ? "blur" : "pixel";
  ocs.storage.set("mode", mode);
  ui();
};
$("undo").onclick = () => {
  marks.pop();
  redraw();
};
$("copy").onclick = copy;

ui();
await ocs.window.show();
