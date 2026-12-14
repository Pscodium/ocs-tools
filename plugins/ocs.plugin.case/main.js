// Plugin oficial "Maiúsculas e formatos". Mostra todas as conversões; clique copia.
import ocs from "/__sdk/ocs.js";
import { CASES, convert } from "./lib.js";

const $ = (id) => document.getElementById(id);
const keys = Object.keys(CASES);
let selected = 0;

function render() {
  const text = $("input").value;
  $("list").replaceChildren(
    ...keys.map((key, i) => {
      const li = document.createElement("li");
      li.dataset.case = key;
      li.className = i === selected ? "selected" : "";
      li.innerHTML = `<span class="muted label"></span><span class="mono value"></span>`;
      li.querySelector(".label").textContent = CASES[key].label;
      li.querySelector(".value").textContent = convert(key, text);
      li.onclick = () => copy(i);
      return li;
    }),
  );
}

async function copy(i) {
  selected = i;
  const value = convert(keys[i], $("input").value);
  render();
  if (!value) return;
  await ocs.clipboard.writeText(value);
  $("status").textContent = `Copiado como ${CASES[keys[i]].label} ✓`;
}

async function paste() {
  const text = await ocs.clipboard.readText();
  if (text != null) $("input").value = text;
  render();
}

$("input").oninput = render;
$("paste").onclick = paste;
addEventListener("keydown", (e) => {
  if (e.key === "Escape") ocs.done();
  else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    selected = (selected + (e.key === "ArrowDown" ? 1 : keys.length - 1)) % keys.length;
    render();
  } else if (e.key === "Enter" && (e.ctrlKey || e.target.tagName !== "TEXTAREA")) {
    e.preventDefault();
    copy(selected);
  }
});
await paste();
