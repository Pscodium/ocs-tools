// Plugin oficial "Gerador de ids". `generate` (no-view) usa as últimas opções.
import ocs from "/__sdk/ocs.js";
import { generate, KINDS } from "./lib.js";

const saved = { kind: "v4", upper: false, hyphens: true, ...((await ocs.storage.get("prefs")) ?? {}) };

if (ocs.command === "generate") {
  try {
    await ocs.clipboard.writeText(generate(saved.kind, saved));
  } finally {
    await ocs.done();
  }
} else {
  const $ = (id) => document.getElementById(id);
  let kind = saved.kind in KINDS ? saved.kind : "v4";
  $("upper").checked = saved.upper;
  $("hyphens").checked = saved.hyphens;

  const opts = () => ({ upper: $("upper").checked, hyphens: $("hyphens").checked });
  const save = () => ocs.storage.set("prefs", { kind, ...opts() });

  function renderKinds() {
    $("kinds").replaceChildren(
      ...Object.entries(KINDS).map(([k, { label }]) => {
        const b = document.createElement("button");
        b.textContent = label;
        b.dataset.kind = k;
        b.className = k === kind ? "active" : "";
        b.onclick = () => {
          kind = k;
          save();
          renderKinds();
        };
        return b;
      }),
    );
    const isUuid = kind === "v4" || kind === "v7";
    $("upper").disabled = $("hyphens").disabled = !isUuid;
  }

  async function run() {
    const n = Math.max(1, Math.min(100, Number($("count").value) || 1));
    const ids = Array.from({ length: n }, () => generate(kind, opts()));
    await ocs.clipboard.writeText(ids.join("\n"));
    $("list").prepend(
      ...ids.map((id) => {
        const li = document.createElement("li");
        li.textContent = id;
        li.dataset.testid = "uuid-item";
        li.onclick = async () => {
          await ocs.clipboard.writeText(id);
          $("status").textContent = `Copiado: ${id}`;
        };
        return li;
      }),
    );
    while ($("list").children.length > 200) $("list").lastChild.remove();
    $("status").textContent = n === 1 ? `Copiado: ${ids[0]}` : `${n} ids copiados (um por linha)`;
  }

  $("generate").onclick = run;
  $("upper").onchange = $("hyphens").onchange = save;
  addEventListener("keydown", (e) => {
    if (e.key === "Escape") ocs.done();
    else if (e.key === "Enter" && e.target.tagName !== "BUTTON") run();
  });
  renderKinds();
}
