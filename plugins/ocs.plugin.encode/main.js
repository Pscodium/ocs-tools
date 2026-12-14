// Plugin oficial "Codificar / decodificar". Converte enquanto digita.
import ocs from "/__sdk/ocs.js";
import { CODECS, convert, guess } from "./lib.js";

const $ = (id) => document.getElementById(id);
const prefs = { codec: "base64", direction: "encode", ...((await ocs.storage.get("prefs")) ?? {}) };
let codec = prefs.codec in CODECS ? prefs.codec : "base64";
let direction = prefs.direction === "decode" ? "decode" : "encode";

function save() {
  ocs.storage.set("prefs", { codec, direction });
}

function render() {
  $("codecs").replaceChildren(
    ...Object.entries(CODECS).map(([k, { label }]) => {
      const b = document.createElement("button");
      b.textContent = label;
      b.dataset.codec = k;
      b.className = k === codec ? "active" : "";
      b.onclick = () => {
        codec = k;
        save();
        render();
      };
      return b;
    }),
  );
  $("encode").className = direction === "encode" ? "active" : "";
  $("decode").className = direction === "decode" ? "active" : "";
  run();
}

function run() {
  const text = $("input").value;
  const r = text ? convert(codec, direction, text) : { ok: true, text: "" };
  $("output").value = r.ok ? r.text : "";
  $("status").textContent = r.ok ? "" : r.error;
  const g = direction === "decode" && text ? guess(text) : null;
  $("hint").textContent = g && g !== codec ? `Parece ${CODECS[g].label}` : "";
  $("hint").onclick = g ? () => ((codec = g), save(), render()) : null;
  $("hint").style.cursor = g ? "pointer" : "";
}

async function copy() {
  if (!$("output").value) return;
  await ocs.clipboard.writeText($("output").value);
  $("status").textContent = "";
  $("hint").textContent = "Copiado ✓";
}

$("encode").onclick = () => ((direction = "encode"), save(), render());
$("decode").onclick = () => ((direction = "decode"), save(), render());
$("swap").onclick = () => {
  $("input").value = $("output").value;
  direction = direction === "encode" ? "decode" : "encode";
  save();
  render();
};
$("paste").onclick = async () => {
  const text = await ocs.clipboard.readText();
  if (text == null) return;
  $("input").value = text;
  const g = guess(text);
  if (g) {
    codec = g;
    direction = "decode";
    save();
  }
  render();
};
$("input").oninput = run;
$("copy").onclick = copy;
addEventListener("keydown", (e) => {
  if (e.key === "Escape") ocs.done();
  else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    copy();
  }
});
render();
