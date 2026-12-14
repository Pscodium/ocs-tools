// Empacota os plugins oficiais (plugins/<id>/) para a loja (ADR 0015):
// um zip por plugin + catalog.json. Com TAURI_SIGNING_PRIVATE_KEY no ambiente,
// assina cada zip e o catálogo com a chave do updater (gera catalog.json.sig).
//
//   node scripts/build-plugins.mjs <tag>                 → dist-plugins/, URLs da release <tag>
//   node scripts/build-plugins.mjs --src X --out Y       → sem tag (e2e: URLs fictícias, sem assinatura)
//   --prev <catalog.json>                                 → plugin com mesma id+versão no catálogo anterior
//                                                           reaproveita url/tamanho/assinatura (não zipa nem
//                                                           assina de novo; o zip fica na release antiga). ADR 0018.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : fallback;
};
const tag = args.find((a, i) => !a.startsWith("--") && !args[i - 1]?.startsWith("--"));
const src = resolve(opt("--src", "plugins"));
const out = resolve(opt("--out", "dist-plugins"));
const base = tag
  ? `https://github.com/Pscodium/ocs-tools/releases/download/${tag}`
  : "https://example.invalid/store";
const TAR =
  process.platform === "win32" ? join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe") : "bsdtar";
const prevFile = opt("--prev");
const prev = new Map(
  prevFile && existsSync(prevFile)
    ? JSON.parse(readFileSync(prevFile, "utf8")).plugins.map((p) => [`${p.id}@${p.version}`, p])
    : [],
);
const signing = Boolean(process.env.TAURI_SIGNING_PRIVATE_KEY);

function sign(file) {
  if (!signing) return "";
  execFileSync("pnpm", ["tauri", "signer", "sign", file], { stdio: "ignore", shell: true });
  return readFileSync(`${file}.sig`, "utf8").trim();
}

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });

const plugins = [];
for (const name of existsSync(src) ? readdirSync(src).sort() : []) {
  const dir = join(src, name);
  if (!statSync(dir).isDirectory() || !existsSync(join(dir, "manifest.json"))) continue;
  const m = JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8"));
  if (m.id !== name || !m.id.startsWith("ocs.plugin.")) {
    throw new Error(`${name}: id precisa ser igual à pasta e começar com ocs.plugin.`);
  }
  const reuse = prev.get(`${m.id}@${m.version}`);
  if (reuse) {
    plugins.push({
      id: m.id,
      name: m.name,
      version: m.version,
      description: m.description ?? "",
      minAppVersion: m.minAppVersion ?? null,
      permissions: m.permissions ?? [],
      commands: (m.commands ?? []).map((c) => c.title),
      url: reuse.url,
      size: reuse.size,
      signature: reuse.signature,
    });
    console.log(`  ${m.id} ${m.version} (mesma versão: reaproveitado)`);
    continue;
  }
  const file = `${m.id}-${m.version}.zip`;
  const zip = join(out, file);
  // bsdtar (vem no Windows 10+) cria zip com -a pela extensão. Caminho fixo:
  // o tar do Git Bash é GNU e não faz zip.
  execFileSync(TAR, ["-a", "-c", "-f", zip, "--exclude", "*.test.mjs", "-C", dir, "."]);
  plugins.push({
    id: m.id,
    name: m.name,
    version: m.version,
    description: m.description ?? "",
    minAppVersion: m.minAppVersion ?? null,
    permissions: m.permissions ?? [],
    commands: (m.commands ?? []).map((c) => c.title),
    url: `${base}/${file}`,
    size: statSync(zip).size,
    signature: sign(zip),
  });
  console.log(`  ${m.id} ${m.version}`);
}

const catalog = join(out, "catalog.json");
writeFileSync(catalog, JSON.stringify({ schema: 1, plugins }, null, 2) + "\n");
sign(catalog);
console.log(`catálogo: ${plugins.length} plugin(s) em ${out}${signing ? " (assinado)" : ""}`);
