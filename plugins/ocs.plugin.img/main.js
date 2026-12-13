// Plugin oficial "Imagens": tudo no Canvas da própria webview. Reencodar a
// imagem descarta os metadados (EXIF/GPS). Arquivo entra por drag-drop ou
// <input type="file"> e sai pelo "Salvar como" nativo (ocs.fs.save).
import ocs from "/__sdk/ocs.js";

const $ = (id) => document.getElementById(id);
const EXT = { "image/webp": "webp", "image/jpeg": "jpg", "image/png": "png" };

let source = null; // { bitmap, name, size, type }
let output = null; // Blob atual
let pending = 0;

const prefs = { format: "image/webp", quality: 82, ...((await ocs.storage.get("prefs")) ?? {}) };
$("format").value = prefs.format;
$("quality").value = prefs.quality;

function kb(bytes) {
  return bytes < 1024 * 1024 ? `${Math.max(1, Math.round(bytes / 1024))} KB` : `${(bytes / 1048576).toFixed(1)} MB`;
}

function baseName(name) {
  return name.replace(/\.[^.]+$/, "") || "imagem";
}

async function load(file) {
  if (!file || !file.type.startsWith("image/")) {
    $("status").textContent = "Isso não parece uma imagem.";
    return;
  }
  try {
    // `from-image`: aplica a rotação do EXIF antes de descartá-lo.
    const bitmap = await createImageBitmap(file, { imageOrientation: "from-image" });
    source?.bitmap.close();
    source = { bitmap, name: file.name, size: file.size, type: file.type };
  } catch {
    $("status").textContent = "Não foi possível abrir essa imagem.";
    return;
  }
  $("status").textContent = "";
  $("width").value = source.bitmap.width;
  $("height").value = source.bitmap.height;
  $("info").textContent = `${source.name} · ${source.bitmap.width} × ${source.bitmap.height} · ${kb(source.size)}`;
  $("drop").hidden = true;
  $("editor").hidden = false;
  render();
}

function ratio() {
  return source.bitmap.height / source.bitmap.width;
}

function setScale(scale) {
  $("width").value = Math.max(1, Math.round(source.bitmap.width * scale));
  $("height").value = Math.max(1, Math.round(source.bitmap.height * scale));
  render();
}

async function render() {
  if (!source) return;
  const id = ++pending;
  const width = Math.max(1, Math.min(16384, Number($("width").value) || 1));
  const height = Math.max(1, Math.min(16384, Number($("height").value) || 1));
  const format = $("format").value;
  const quality = Number($("quality").value);
  $("qualityRow").hidden = format === "image/png";
  $("qualityValue").textContent = `${quality}%`;

  const canvas = new OffscreenCanvas(width, height);
  const ctx = canvas.getContext("2d");
  if (format === "image/jpeg") {
    // JPEG não tem transparência: fundo branco em vez de preto.
    ctx.fillStyle = "#fff";
    ctx.fillRect(0, 0, width, height);
  }
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(source.bitmap, 0, 0, width, height);
  const blob = await canvas.convertToBlob({ type: format, quality: quality / 100 });
  if (id !== pending) return; // chegou uma mudança mais nova
  output = blob;
  const url = URL.createObjectURL(blob);
  const img = $("preview");
  if (img.src) URL.revokeObjectURL(img.src);
  img.src = url;
  const diff = Math.round((1 - blob.size / source.size) * 100);
  $("result").textContent =
    `${width} × ${height} · ${EXT[format].toUpperCase()} · ${kb(blob.size)}` +
    (diff > 0 ? ` (${diff}% menor)` : diff < 0 ? ` (${-diff}% maior)` : "");
}

function savePrefs() {
  ocs.storage.set("prefs", { format: $("format").value, quality: Number($("quality").value) });
}

$("width").oninput = () => {
  if ($("lock").checked) $("height").value = Math.max(1, Math.round(Number($("width").value) * ratio()));
  render();
};
$("height").oninput = () => {
  if ($("lock").checked) $("width").value = Math.max(1, Math.round(Number($("height").value) / ratio()));
  render();
};
$("format").onchange = () => {
  savePrefs();
  render();
};
$("quality").oninput = render;
$("quality").onchange = savePrefs;
document.querySelectorAll("[data-scale]").forEach((b) => (b.onclick = () => setScale(Number(b.dataset.scale))));

$("save").onclick = async () => {
  if (!output) return;
  const name = `${baseName(source.name)}.${EXT[$("format").value]}`;
  try {
    const saved = await ocs.fs.save(name, output);
    if (saved) $("status").textContent = `Salvo: ${saved}`;
  } catch (e) {
    $("status").textContent = String(e);
  }
};
$("other").onclick = () => {
  $("editor").hidden = true;
  $("drop").hidden = false;
  $("file").value = "";
};
$("file").onchange = (e) => load(e.target.files[0]);

// Drag-drop HTML: o app entrega o conteúdo (File), nunca o caminho.
addEventListener("dragover", (e) => {
  e.preventDefault();
  $("drop").classList.add("over");
});
addEventListener("dragleave", () => $("drop").classList.remove("over"));
addEventListener("drop", (e) => {
  e.preventDefault();
  $("drop").classList.remove("over");
  load(e.dataTransfer.files[0]);
});
addEventListener("keydown", (e) => e.key === "Escape" && ocs.done());
