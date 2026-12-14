// Plugin oficial "Texto para o celular". QR gerado pela Core API (ocs.qr.svg).
import ocs from "/__sdk/ocs.js";
import { bytes, kind, MAX_BYTES, size, wifi } from "./lib.js";

const $ = (id) => document.getElementById(id);
let mode = "text";
let seq = 0;
let timer = 0;

function content() {
  return mode === "wifi" ? ($("ssid").value ? wifi($("ssid").value, $("pass").value) : "") : $("input").value;
}

function render() {
  const text = content();
  const s = size(text);
  const n = bytes(text);
  const label = { url: "Link: o celular oferece abrir", wifi: "Wi-Fi: o celular oferece conectar", text: "Texto" }[kind(text)];
  $("info").className = s === "too-big" ? "error" : "muted";
  $("info").textContent =
    s === "empty"
      ? "Digite ou cole algo."
      : s === "too-big"
        ? `Grande demais: ${n} de no máximo ${MAX_BYTES} bytes.`
        : `${label} · ${n} bytes${s === "dense" ? " · QR denso, aproxime a câmera" : ""}`;
  const mine = ++seq;
  clearTimeout(timer);
  if (s === "empty" || s === "too-big") {
    $("qr").replaceChildren();
    return;
  }
  // Espera parar de digitar: um QR por tecla enfileiraria centenas de chamadas.
  timer = setTimeout(() => draw(text, mine), 150);
}

async function draw(text, mine) {
  if (mine !== seq) return;
  try {
    const svg = await ocs.qr.svg(text.trim() || text);
    if (mine === seq) $("qr").innerHTML = svg; // SVG gerado pelo app (só retângulos), não pelo usuário
  } catch (e) {
    if (mine === seq) {
      $("qr").replaceChildren();
      $("info").className = "error";
      $("info").textContent = String(e);
    }
  }
}

function setMode(m) {
  mode = m;
  $("tab-text").classList.toggle("active", m === "text");
  $("tab-wifi").classList.toggle("active", m === "wifi");
  $("input").hidden = m !== "text";
  $("wifi").hidden = m !== "wifi";
  $("paste").hidden = m !== "text";
  render();
}

async function paste() {
  const text = await ocs.clipboard.readText();
  if (text != null) $("input").value = text;
  render();
}

for (const id of ["input", "ssid", "pass"]) $(id).oninput = render;
$("tab-text").onclick = () => setMode("text");
$("tab-wifi").onclick = () => setMode("wifi");
$("paste").onclick = paste;
addEventListener("keydown", (e) => {
  if (e.key === "Escape") ocs.done();
});
await paste();
