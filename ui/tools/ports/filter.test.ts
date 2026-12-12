import { test } from "node:test";
import assert from "node:assert/strict";
import { filterEntries, formatEndpoint, type PortEntry } from "./filter.ts";

const entry = (over: Partial<PortEntry>): PortEntry => ({
  protocol: "tcp",
  localAddress: "127.0.0.1",
  localPort: 3000,
  remoteAddress: null,
  remotePort: null,
  state: "LISTEN",
  listening: true,
  pid: 1234,
  process: "node.exe",
  ...over,
});

const entries = [
  entry({}),
  entry({ localPort: 5432, pid: 99, process: "postgres.exe" }),
  entry({ localPort: 30001, pid: 3000, process: "chrome.exe", state: "ESTABLISHED", listening: false, remoteAddress: "1.2.3.4", remotePort: 443 }),
  entry({ protocol: "udp", localPort: 53, state: null, pid: 7, process: "dns.exe" }),
];
const ports = (list: PortEntry[]) => list.map((e) => e.localPort);

test("número casa prefixo de porta ou PID exato", () => {
  assert.deepEqual(ports(filterEntries(entries, "300", false)), [3000, 30001]);
  assert.deepEqual(ports(filterEntries(entries, "99", false)), [5432]);
});

test("texto casa processo, endereço e estado, sem diferenciar caixa", () => {
  assert.deepEqual(ports(filterEntries(entries, "POSTGRES", false)), [5432]);
  assert.deepEqual(ports(filterEntries(entries, "1.2.3", false)), [30001]);
  assert.deepEqual(ports(filterEntries(entries, "udp", false)), [53]);
});

test("vários termos precisam casar todos", () => {
  assert.deepEqual(ports(filterEntries(entries, "node 3000", false)), [3000]);
  assert.deepEqual(ports(filterEntries(entries, "node 5432", false)), []);
});

test("só portas abertas esconde conexões estabelecidas", () => {
  assert.deepEqual(ports(filterEntries(entries, "", true)), [3000, 5432, 53]);
});

test("endpoint formata IPv6 entre colchetes", () => {
  assert.equal(formatEndpoint("::1", 80), "[::1]:80");
  assert.equal(formatEndpoint("0.0.0.0", 80), "0.0.0.0:80");
});
