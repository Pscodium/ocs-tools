// Plugin oficial "JSON". `format-clipboard` (no-view) formata o clipboard no lugar.
import ocs from "/__sdk/ocs.js";
import { describe, parse, query, stringify } from "./lib.js";

const prefs = { indent: "2", sort: false, ...((await ocs.storage.get("prefs")) ?? {}) };
const indentOf = (v) => (v === "tab" ? "\t" : Number(v));

if (ocs.command === "format-clipboard") {
  try {
    const text = await ocs.clipboard.readText();
    const r = text == null ? null : parse(text);
    if (r?.ok) await ocs.clipboard.writeText(stringify(r.value, indentOf(prefs.indent) || 2, prefs.sort));
  } finally {
    await ocs.done();
  }
} else {
  const $ = (id) => document.getElementById(id);
  $("indent").value = prefs.indent;
  $("sort").checked = prefs.sort;

  function run() {
    const text = $("input").value;
    const status = $("status");
    status.className = "muted";
    if (!text.trim()) {
      $("output").value = "";
      status.textContent = "Cole ou digite um JSON. Esc fecha.";
      return;
    }
    const parsed = parse(text);
    if (!parsed.ok) {
      $("output").value = "";
      status.className = "error";
      status.textContent = parsed.error;
      return;
    }
    const q = query(parsed.value, $("query").value);
    if (!q.ok) {
      $("output").value = "";
      status.className = "error";
      status.textContent = `Caminho: ${q.error}`;
      return;
    }
    const out =
      typeof q.value === "string" && $("query").value.trim()
        ? q.value
        : stringify(q.value, indentOf($("indent").value), $("sort").checked);
    $("output").value = out;
    status.className = "ok";
    status.textContent = `JSON válido · ${describe(parsed.value)}${$("query").value.trim() ? ` · resultado: ${describe(q.value)}` : ""}`;
  }

  async function copy() {
    if (!$("output").value) return;
    await ocs.clipboard.writeText($("output").value);
    $("status").textContent += " · copiado ✓";
  }

  const save = () => ocs.storage.set("prefs", { indent: $("indent").value, sort: $("sort").checked });
  $("input").oninput = $("query").oninput = run;
  $("indent").onchange = $("sort").onchange = () => (save(), run());
  $("copy").onclick = copy;
  $("paste").onclick = async () => {
    const text = await ocs.clipboard.readText();
    if (text != null) $("input").value = text;
    run();
  };
  addEventListener("keydown", (e) => {
    if (e.key === "Escape") ocs.done();
    else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      copy();
    }
  });

  // Abre já com o JSON do clipboard, se houver um válido.
  const clip = await ocs.clipboard.readText().catch(() => null);
  if (clip && parse(clip).ok) $("input").value = clip;
  run();
}
