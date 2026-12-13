// Plugin de exemplo do OCS Tools. Sem build: HTML + JS puro usando o SDK
// servido pelo app. Ver docs/plugins.md.
import ocs from "/__sdk/ocs.js";

const MAX = 10;

async function history() {
  const saved = await ocs.storage.get("history");
  return Array.isArray(saved) ? saved : [];
}

async function generate(upper) {
  let id = crypto.randomUUID();
  if (upper) id = id.toUpperCase();
  await ocs.clipboard.writeText(id);
  const next = [id, ...(await history()).filter((h) => h !== id)].slice(0, MAX);
  await ocs.storage.set("history", next);
  return id;
}

if (ocs.command === "generate") {
  // `no-view`: roda numa webview invisível, faz o trabalho e fecha.
  const upper = (await ocs.storage.get("upper")) === true;
  try {
    await generate(upper);
  } finally {
    await ocs.done();
  }
} else {
  const $ = (id) => document.getElementById(id);
  const upperBox = $("upper");
  upperBox.checked = (await ocs.storage.get("upper")) === true;

  async function render(status) {
    const list = $("history");
    list.replaceChildren(
      ...(await history()).map((id) => {
        const li = document.createElement("li");
        li.textContent = id;
        li.dataset.testid = "uuid-item";
        li.onclick = async () => {
          await ocs.clipboard.writeText(id);
          $("status").textContent = "Copiado: " + id;
        };
        return li;
      }),
    );
    if (status) $("status").textContent = status;
  }

  $("generate").onclick = async () => {
    const id = await generate(upperBox.checked);
    await render("Copiado: " + id);
  };
  upperBox.onchange = () => ocs.storage.set("upper", upperBox.checked);
  addEventListener("keydown", (e) => e.key === "Escape" && ocs.done());
  await render();
}
