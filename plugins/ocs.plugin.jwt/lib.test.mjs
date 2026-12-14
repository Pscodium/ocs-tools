import assert from "node:assert/strict";
import { test } from "node:test";
import { clean, dates, decode, relative, status } from "./lib.js";

const enc = (o) => Buffer.from(JSON.stringify(o)).toString("base64url");
const jwt = (payload, header = { alg: "HS256", typ: "JWT" }) => `${enc(header)}.${enc(payload)}.c2ln`;

test("decodifica header e payload (inclusive UTF-8)", () => {
  const out = decode(jwt({ sub: "1", name: "João" }));
  assert.equal(out.alg, "HS256");
  assert.deepEqual(out.payload, { sub: "1", name: "João" });
  assert.equal(out.signature, "c2ln");
});

test("aceita Bearer e aspas", () => {
  assert.equal(clean(' "Bearer a.b.c" '), "a.b.c");
  assert.equal(decode(`Bearer ${jwt({ a: 1 })}`).payload.a, 1);
});

test("erros claros", () => {
  assert.throws(() => decode(""), /cole um JWT/);
  assert.throws(() => decode("a.b"), /3 partes/);
  assert.throws(() => decode("a.b.c.d.e"), /JWE/);
  assert.throws(() => decode("!!.e30.x"), /header/);
  assert.throws(() => decode(`${enc({})}.bm9wZQ.x`), /payload/);
});

test("status por exp e nbf", () => {
  assert.equal(status({ exp: 100 }, 50), "valid");
  assert.equal(status({ exp: 100 }, 100), "expired");
  assert.equal(status({ nbf: 200, exp: 300 }, 100), "not-yet");
  assert.equal(status({}, 1), "no-exp");
});

test("datas relativas", () => {
  assert.equal(relative(1000, 1000 - 30), "em 30 s");
  assert.equal(relative(0, 7200), "há 2 h");
  assert.equal(relative(3 * 86400, 0), "em 3 dias");
  assert.deepEqual(
    dates({ exp: 3600, iat: 0, foo: 1 }, 0).map((d) => [d.claim, d.relative]),
    [["exp", "em 1 h"], ["iat", "em 0 s"]],
  );
});
