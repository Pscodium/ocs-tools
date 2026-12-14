// Plugin oficial "Data e hora". Nada de relógio em background: "agora" é
// recalculado só quando o usuário digita ou a janela ganha foco.
import ocs from "/__sdk/ocs.js";
import { inZone, parseInput, rows } from "./lib.js";

if (ocs.command === "copy-now") {
  try {
    await ocs.clipboard.writeText(String(Math.floor(Date.now() / 1000)));
  } finally {
    await ocs.done();
  }
} else {
  const $ = (id) => document.getElementById(id);
  const local = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const DEFAULT = [local, "UTC", "America/New_York", "Europe/London", "Asia/Tokyo"];
  let zones = (await ocs.storage.get("zones")) ?? [...new Set(DEFAULT)];

  function row(label, value, onRemove) {
    const tr = document.createElement("tr");
    const l = document.createElement("td");
    l.textContent = label;
    const v = document.createElement("td");
    v.className = "value";
    v.textContent = value;
    v.onclick = async () => {
      await ocs.clipboard.writeText(value);
      $("status").textContent = `Copiado: ${value}`;
    };
    tr.append(l, v);
    if (onRemove) {
      const rm = document.createElement("td");
      rm.className = "rm";
      const b = document.createElement("button");
      b.className = "link";
      b.textContent = "✕";
      b.title = "Remover fuso";
      b.onclick = onRemove;
      rm.append(b);
      tr.append(rm);
    }
    return tr;
  }

  function render() {
    const now = Date.now();
    const r = parseInput($("input").value, now);
    if (r.error) {
      $("status").className = "error";
      $("status").textContent = r.error;
      return;
    }
    $("status").className = "muted";
    $("status").textContent = r.unit ? `Lido como ${r.unit}` : $("input").value.trim() ? "" : "Mostrando agora";
    $("rows").replaceChildren(...rows(r.ms, now).map(([l, v]) => row(l, v)));
    $("zones").replaceChildren(
      ...zones.map((z) =>
        row(z === local ? `${z} (este PC)` : z, inZone(r.ms, z), () => {
          zones = zones.filter((x) => x !== z);
          ocs.storage.set("zones", zones);
          render();
        }),
      ),
    );
  }

  function addZone() {
    const z = $("zone").value.trim();
    try {
      new Intl.DateTimeFormat("en", { timeZone: z });
    } catch {
      $("status").className = "error";
      $("status").textContent = `Fuso desconhecido: ${z}`;
      return;
    }
    if (!zones.includes(z)) zones.push(z);
    ocs.storage.set("zones", zones);
    $("zone").value = "";
    render();
  }

  $("zonelist").replaceChildren(
    ...(Intl.supportedValuesOf?.("timeZone") ?? []).map((z) => Object.assign(document.createElement("option"), { value: z })),
  );
  $("input").oninput = render;
  $("add").onclick = addZone;
  $("zone").onkeydown = (e) => e.key === "Enter" && addZone();
  addEventListener("focus", render);
  addEventListener("keydown", (e) => e.key === "Escape" && ocs.done());

  // Abre já convertendo um timestamp copiado, se houver.
  const clip = (await ocs.clipboard.readText().catch(() => null))?.trim();
  if (clip && /^\d{9,16}$/.test(clip)) $("input").value = clip;
  render();
}
