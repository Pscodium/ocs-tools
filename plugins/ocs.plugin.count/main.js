// Plugin oficial "Contar texto". Abre com o texto do clipboard e conta enquanto digita.
import ocs from "/__sdk/ocs.js";
import { duration, stats, topWords } from "./lib.js";

const $ = (id) => document.getElementById(id);
const fmt = new Intl.NumberFormat("pt-BR");

function render() {
  const text = $("input").value;
  const s = stats(text);
  const cells = [
    ["chars", "Caracteres", fmt.format(s.chars)],
    ["chars-no-spaces", "Sem espaços", fmt.format(s.charsNoSpaces)],
    ["words", "Palavras", fmt.format(s.words)],
    ["lines", "Linhas", fmt.format(s.lines)],
    ["sentences", "Frases", fmt.format(s.sentences)],
    ["paragraphs", "Parágrafos", fmt.format(s.paragraphs)],
    ["bytes", "Bytes (UTF-8)", fmt.format(s.bytes)],
    ["read", "Leitura", duration(s.readSeconds)],
    ["speak", "Fala", duration(s.speakSeconds)],
  ];
  $("stats").replaceChildren(
    ...cells.map(([key, label, value]) => {
      const div = document.createElement("div");
      div.className = "cell";
      div.dataset.stat = key;
      div.innerHTML = `<b></b><span class="muted"></span>`;
      div.querySelector("b").textContent = value;
      div.querySelector("span").textContent = label;
      return div;
    }),
  );
  const top = topWords(text);
  $("top").textContent = top.length ? "Mais repetidas: " + top.map(([w, n]) => `${w} (${n})`).join(", ") : "";
}

async function paste() {
  const text = await ocs.clipboard.readText();
  if (text != null) $("input").value = text;
  render();
}

$("input").oninput = render;
$("paste").onclick = paste;
$("clear").onclick = () => {
  $("input").value = "";
  render();
  $("input").focus();
};
addEventListener("keydown", (e) => {
  if (e.key === "Escape") ocs.done();
});
await paste();
