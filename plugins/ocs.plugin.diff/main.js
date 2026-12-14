// Plugin oficial "Comparar textos". Tudo no JS, nada sai da janela.
import ocs from "/__sdk/ocs.js";
import { sideBySide, stats, unified } from "./lib.js";

const $ = (id) => document.getElementById(id);
let rows = [];

function cell(side, row) {
  const div = document.createElement("div");
  div.className = `cell ${row.type}${side.n ? "" : " blank"}`;
  if (!side.n) return div;
  const n = document.createElement("span");
  n.className = "n";
  n.textContent = side.n;
  const t = document.createElement("span");
  t.className = "t";
  if (row.words) {
    for (const p of row.words[side.key]) {
      const s = document.createElement(p.changed ? "mark" : "span");
      s.textContent = p.text;
      t.append(s);
    }
  } else t.textContent = side.text;
  div.append(n, t);
  return div;
}

function render() {
  const a = $("a").value;
  const b = $("b").value;
  const out = $("out");
  if (!a && !b) {
    rows = [];
    out.replaceChildren();
    $("stats").textContent = "";
    return;
  }
  rows = sideBySide(a, b, { ignoreCase: $("case").checked, ignoreWhitespace: $("space").checked });
  const s = stats(rows);
  $("stats").textContent =
    s.added + s.removed + s.changed === 0 ? "Textos iguais" : `+${s.added} −${s.removed} ~${s.changed} linhas`;
  out.replaceChildren(
    ...rows.flatMap((r) => [
      cell({ ...(r.left ?? {}), key: "left" }, r),
      cell({ ...(r.right ?? {}), key: "right" }, r),
    ]),
  );
}

async function paste(id) {
  const text = await ocs.clipboard.readText();
  if (text != null) $(id).value = text;
  render();
}

for (const id of ["a", "b"]) $(id).oninput = render;
$("case").onchange = render;
$("space").onchange = render;
$("paste-a").onclick = () => paste("a");
$("paste-b").onclick = () => paste("b");
$("swap").onclick = () => {
  [$("a").value, $("b").value] = [$("b").value, $("a").value];
  render();
};
$("copy").onclick = async () => {
  if (!rows.length) return;
  await ocs.clipboard.writeText(unified(rows));
  $("copy").textContent = "Copiado ✓";
  setTimeout(() => ($("copy").textContent = "Copiar diff"), 1200);
};
addEventListener("keydown", (e) => {
  if (e.key === "Escape") ocs.done();
});
