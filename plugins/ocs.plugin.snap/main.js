// Plugin oficial "Captura com anotação" (overlay). 1) Arraste a área, ou
// Enter para a tela inteira. 2) Anote. 3) Enter/Ctrl+C copia, Ctrl+S salva
// PNG. O frame congelado é do app (screen:capture) e some ao fechar.
import ocs from "/__sdk/ocs.js";
import { arrowHead, barPosition, fileName, rectFrom } from "./lib.js";

const $ = (id) => document.getElementById(id);
const canvas = $("screen");
const ctx = canvas.getContext("2d");

const frame = await ocs.screen.frame();
const original = new ImageData(frame.data, frame.width, frame.height);
canvas.width = frame.width;
canvas.height = frame.height;
ctx.putImageData(original, 0, 0);
const scale = frame.width / innerWidth; // px do frame por px CSS

const TOOLS = [
  ["arrow", "↗", "Seta (A)", "a"],
  ["rect", "▭", "Retângulo (R)", "r"],
  ["pen", "✎", "Caneta (D)", "d"],
  ["marker", "▬", "Marca-texto (H)", "h"],
  ["text", "T", "Texto (T)", "t"],
  ["blur", "▦", "Desfoque (B)", "b"],
];
const COLORS = ["#ff3b30", "#ffcc00", "#34c759", "#0a84ff", "#ffffff", "#000000"];

const prefs = { tool: "arrow", color: COLORS[0], ...((await ocs.storage.get("prefs")) ?? {}) };
let tool = TOOLS.some((t) => t[0] === prefs.tool) ? prefs.tool : "arrow";
let color = COLORS.includes(prefs.color) ? prefs.color : COLORS[0];
let area = null; // px do frame
const shapes = [];
let drag = null; // { start, shape? }
const line = Math.max(2, Math.round(3 * scale));

const toFrame = (e) => ({ x: e.clientX * scale, y: e.clientY * scale });
const css = (v) => `${v / scale}px`;

function place(el, r) {
  el.hidden = !r;
  if (r) Object.assign(el.style, { left: css(r.x), top: css(r.y), width: css(r.w), height: css(r.h) });
}

function draw(s) {
  ctx.save();
  ctx.strokeStyle = ctx.fillStyle = s.color;
  ctx.lineWidth = line;
  ctx.lineCap = ctx.lineJoin = "round";
  if (s.type === "rect") {
    const r = rectFrom(s.a, s.b);
    ctx.strokeRect(r.x, r.y, r.w, r.h);
  } else if (s.type === "arrow") {
    ctx.beginPath();
    ctx.moveTo(s.a.x, s.a.y);
    ctx.lineTo(s.b.x, s.b.y);
    ctx.stroke();
    const [l, r] = arrowHead(s.a, s.b, line * 5);
    ctx.beginPath();
    ctx.moveTo(s.b.x, s.b.y);
    ctx.lineTo(l.x, l.y);
    ctx.lineTo(r.x, r.y);
    ctx.closePath();
    ctx.fill();
  } else if (s.type === "pen" || s.type === "marker") {
    if (s.type === "marker") {
      ctx.globalAlpha = 0.35;
      ctx.lineWidth = line * 6;
      ctx.lineCap = "butt";
    }
    ctx.beginPath();
    s.points.forEach((p, i) => (i ? ctx.lineTo(p.x, p.y) : ctx.moveTo(p.x, p.y)));
    ctx.stroke();
  } else if (s.type === "text") {
    ctx.font = `600 ${s.size}px "Segoe UI", system-ui, sans-serif`;
    ctx.textBaseline = "top";
    ctx.lineWidth = Math.max(2, s.size / 8);
    ctx.strokeStyle = s.color === "#000000" ? "#ffffff" : "#000000";
    ctx.strokeText(s.text, s.a.x, s.a.y);
    ctx.fillText(s.text, s.a.x, s.a.y);
  } else if (s.type === "blur") {
    const r = rectFrom(s.a, s.b);
    if (r.w < 2 || r.h < 2) return ctx.restore();
    // Pixeliza: blocos proporcionais, texto some mesmo em áreas pequenas.
    const block = Math.max(8, Math.round(Math.min(r.w, r.h) / 4));
    const tw = Math.ceil(r.w / block);
    const th = Math.ceil(r.h / block);
    const tmp = new OffscreenCanvas(tw, th);
    tmp.getContext("2d").drawImage(canvas, r.x, r.y, r.w, r.h, 0, 0, tw, th);
    ctx.beginPath();
    ctx.rect(r.x, r.y, r.w, r.h);
    ctx.clip();
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(tmp, 0, 0, tw, th, r.x, r.y, tw * block, th * block);
  }
  ctx.restore();
}

function redraw(extra) {
  ctx.putImageData(original, 0, 0);
  for (const s of shapes) draw(s);
  if (extra) draw(extra);
}

function renderBar() {
  $("tools").replaceChildren(
    ...TOOLS.map(([id, icon, title]) => {
      const b = document.createElement("button");
      b.textContent = icon;
      b.title = title;
      b.dataset.tool = id;
      b.className = id === tool ? "active" : "";
      b.onclick = () => setTool(id);
      return b;
    }),
  );
  $("colors").replaceChildren(
    ...COLORS.map((c, i) => {
      const b = document.createElement("button");
      b.className = `swatch${c === color ? " active" : ""}`;
      b.style.background = c;
      b.title = `Cor ${i + 1}`;
      b.onclick = () => setColor(c);
      return b;
    }),
  );
}

function layout() {
  $("shade").classList.toggle("full", !area);
  place($("area"), area);
  $("bar").hidden = !area;
  $("hint").textContent = area
    ? ""
    : "Arraste para escolher a área · Enter: tela inteira · Esc: cancelar";
  $("hint").hidden = !!area;
  if (!area) return;
  const bar = $("bar").getBoundingClientRect();
  const pos = barPosition(
    { x: area.x / scale, y: area.y / scale, w: area.w / scale, h: area.h / scale },
    { w: bar.width, h: bar.height },
    { w: innerWidth, h: innerHeight },
  );
  Object.assign($("bar").style, { left: `${pos.left}px`, top: `${pos.top}px` });
}

function savePrefs() {
  ocs.storage.set("prefs", { tool, color });
}
function setTool(t) {
  commitText();
  tool = t;
  savePrefs();
  renderBar();
}
function setColor(c) {
  color = c;
  savePrefs();
  renderBar();
}

// ---- texto ----
let editing = null; // { a, size }
function startText(p) {
  commitText();
  const size = Math.round(20 * scale);
  editing = { a: p, size };
  const input = $("text");
  Object.assign(input.style, {
    left: css(p.x),
    top: css(p.y),
    fontSize: css(size),
    color,
  });
  input.value = "";
  input.hidden = false;
  setTimeout(() => input.focus());
}
function commitText() {
  const input = $("text");
  if (editing && input.value.trim()) {
    shapes.push({ type: "text", a: editing.a, size: editing.size, text: input.value, color });
    redraw();
  }
  editing = null;
  input.hidden = true;
}
$("text").onkeydown = (e) => {
  e.stopPropagation();
  if (e.key === "Enter") commitText();
  else if (e.key === "Escape") {
    editing = null;
    $("text").hidden = true;
  }
};

// ---- exportar ----
function cropped() {
  commitText();
  const { x, y, w, h } = area;
  return ctx.getImageData(x, y, w, h);
}
async function copy() {
  if (!area) return;
  try {
    await ocs.clipboard.writeImage(cropped());
    await ocs.done();
  } catch (e) {
    $("hint").hidden = false;
    $("hint").textContent = String(e);
  }
}
async function save() {
  if (!area) return;
  const img = cropped();
  const off = new OffscreenCanvas(img.width, img.height);
  off.getContext("2d").putImageData(img, 0, 0);
  const blob = await off.convertToBlob({ type: "image/png" });
  try {
    if (await ocs.fs.save(fileName(), blob)) await ocs.done();
  } catch (e) {
    $("hint").hidden = false;
    $("hint").textContent = String(e);
  }
}

// ---- ponteiro ----
addEventListener("pointerdown", (e) => {
  if (e.button === 2) return ocs.done();
  if (e.button !== 0 || e.target.closest("#bar") || e.target.id === "text") return;
  const p = toFrame(e);
  document.documentElement.setPointerCapture?.(e.pointerId);
  if (!area) return (drag = { start: p });
  if (tool === "text") return startText(p);
  commitText();
  const s = { type: tool, color, a: p, b: p };
  if (tool === "pen" || tool === "marker") s.points = [p];
  drag = { start: p, shape: s };
});
addEventListener("pointermove", (e) => {
  if (!drag) return;
  const p = toFrame(e);
  if (!drag.shape) {
    const r = rectFrom(drag.start, p);
    place($("area"), r);
    $("shade").classList.remove("full");
    return;
  }
  drag.shape.b = p;
  if (drag.shape.points) drag.shape.points.push(p);
  redraw(drag.shape);
});
addEventListener("pointerup", (e) => {
  if (!drag) return;
  const p = toFrame(e);
  if (!drag.shape) {
    const r = rectFrom(drag.start, p);
    drag = null;
    if (r.w >= 4 && r.h >= 4) area = { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.w), h: Math.round(r.h) };
    return layout();
  }
  const s = drag.shape;
  drag = null;
  s.b = p;
  const moved = Math.hypot(s.b.x - s.a.x, s.b.y - s.a.y) > 3 || (s.points?.length ?? 0) > 2;
  if (moved) shapes.push(s);
  redraw();
});
addEventListener("contextmenu", (e) => e.preventDefault());

addEventListener("keydown", (e) => {
  const k = e.key.toLowerCase();
  if (e.key === "Escape") return ocs.done();
  if (e.key === "Enter") {
    if (!area) {
      area = { x: 0, y: 0, w: frame.width, h: frame.height };
      return layout();
    }
    return copy();
  }
  if (!area) return;
  if (e.ctrlKey && k === "c") return copy();
  if (e.ctrlKey && k === "s") {
    e.preventDefault();
    return save();
  }
  if (e.ctrlKey && k === "z") {
    shapes.pop();
    return redraw();
  }
  const t = TOOLS.find((x) => x[3] === k);
  if (t) return setTool(t[0]);
  const n = Number(e.key);
  if (n >= 1 && n <= COLORS.length) setColor(COLORS[n - 1]);
});

$("undo").onclick = () => (shapes.pop(), redraw());
$("copy").onclick = copy;
$("save").onclick = save;

renderBar();
layout();
await ocs.window.show();
