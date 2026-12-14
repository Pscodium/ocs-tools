// Plugin oficial "JWT". Decodifica localmente; nada sai do computador.
import ocs from "/__sdk/ocs.js";
import { dates, decode, status } from "./lib.js";

const $ = (id) => document.getElementById(id);
const LABEL = { valid: "válido", expired: "expirado", "not-yet": "ainda não vale", "no-exp": "sem expiração" };
let current = null;

function render() {
  const text = $("input").value;
  $("error").hidden = true;
  $("out").hidden = true;
  current = null;
  if (!text.trim()) return;
  try {
    current = decode(text);
  } catch (e) {
    $("error").textContent = e.message;
    $("error").hidden = false;
    return;
  }
  const now = Math.floor(Date.now() / 1000);
  const st = status(current.payload, now);
  $("status").textContent = LABEL[st];
  $("status").className = `badge ${st}`;
  $("alg").textContent = `alg: ${current.alg}`;
  $("payload").textContent = JSON.stringify(current.payload, null, 2);
  $("header").textContent = JSON.stringify(current.header, null, 2);
  $("dates").replaceChildren(
    ...dates(current.payload, now).map((d) => {
      const li = document.createElement("li");
      li.dataset.claim = d.claim;
      li.textContent = `${d.label} (${d.claim}): ${d.when} — ${d.relative}`;
      return li;
    }),
  );
  $("out").hidden = false;
}

async function copy(what) {
  if (!current) return;
  await ocs.clipboard.writeText(JSON.stringify(current[what], null, 2));
  $(`copy-${what}`).textContent = "Copiado ✓";
  setTimeout(() => ($(`copy-${what}`).textContent = "Copiar"), 1200);
}

async function paste() {
  const text = await ocs.clipboard.readText();
  if (text != null) $("input").value = text;
  render();
}

$("input").oninput = render;
$("paste").onclick = paste;
$("copy-payload").onclick = () => copy("payload");
$("copy-header").onclick = () => copy("header");
addEventListener("keydown", (e) => {
  if (e.key === "Escape") ocs.done();
});
await paste();
