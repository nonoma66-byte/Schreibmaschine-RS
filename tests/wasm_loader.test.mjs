import test from "node:test";
import assert from "node:assert/strict";

import {
  clearWasmCache,
  createWasmAbiHandle,
  loadWasmModule,
  pluginAssetUrl,
} from "../app/ui/src/wasmLoader.js";

function uleb(n) {
  const out = [];
  let v = n >>> 0;
  do {
    let b = v & 0x7f;
    v >>>= 7;
    if (v !== 0) b |= 0x80;
    out.push(b);
  } while (v !== 0);
  return out;
}

function sleb(n) {
  const out = [];
  let v = n | 0;
  while (true) {
    let b = v & 0x7f;
    v >>= 7;
    const done = (v === 0 && (b & 0x40) === 0) || (v === -1 && (b & 0x40) !== 0);
    if (!done) b |= 0x80;
    out.push(b);
    if (done) break;
  }
  return out;
}

function str(s) {
  const bytes = [...Buffer.from(s, "utf8")];
  return [...uleb(bytes.length), ...bytes];
}

function section(id, payload) {
  return [id, ...uleb(payload.length), ...payload];
}

function vec(items) {
  return [...uleb(items.length), ...items.flat()];
}

/**
 * Erzeugt ein minimales gültiges WASM-Modul mit linearer Speicher-ABI:
 *   - memory (1 Page)
 *   - alloc(len) -> ptr  (Bump-Allocator ab Offset 64)
 *   - dealloc(ptr, len)  (erhöht Zähler in i32 @ Offset 0)
 *   - echo(ptr, len) -> i64  (kopiert Input in frisch allokierten Puffer, packt (out << 32) | len)
 *   - get_dealloc_count() -> i32  (liest Zähler @ Offset 0)
 */
function buildEchoWasmBytes() {
  const I32 = 0x7f;
  const I64 = 0x7e;

  // Type section
  const types = vec([
    [0x60, ...vec([I32]), ...vec([I32])], // 0: (i32) -> i32
    [0x60, ...vec([I32, I32]), ...vec([])], // 1: (i32, i32) -> ()
    [0x60, ...vec([I32, I32]), ...vec([I64])], // 2: (i32, i32) -> i64
    [0x60, ...vec([]), ...vec([I32])], // 3: () -> i32
  ]);

  // Function section
  const funcs = vec([[0], [1], [2], [3]]);

  // Memory section (min 1 page)
  const memories = vec([[0x00, ...uleb(1)]]);

  // Global section: bump pointer = 64 (mutable i32, signed LEB128)
  const globals = vec([[I32, 0x01, 0x41, ...sleb(64), 0x0b]]);

  // Export section
  const exportsSec = vec([
    [...str("memory"), 0x02, 0x00],
    [...str("alloc"), 0x00, 0x00],
    [...str("dealloc"), 0x00, 0x01],
    [...str("echo"), 0x00, 0x02],
    [...str("get_dealloc_count"), 0x00, 0x03],
  ]);

  // Func 0: alloc(len: i32) -> i32
  const fnAlloc = [
    ...vec([]), // locals
    0x23, 0x00, // global.get 0
    0x23, 0x00, // global.get 0
    0x20, 0x00, // local.get 0
    0x6a, // i32.add
    0x24, 0x00, // global.set 0
    0x0b, // end
  ];

  // Func 1: dealloc(ptr: i32, len: i32)
  const fnDealloc = [
    ...vec([]),
    0x41, 0x00, // i32.const 0
    0x41, 0x00, // i32.const 0
    0x28, 0x02, 0x00, // i32.load
    0x41, 0x01, // i32.const 1
    0x6a, // i32.add
    0x36, 0x02, 0x00, // i32.store
    0x0b,
  ];

  // Func 2: echo(ptr: i32, len: i32) -> i64
  // locals: 2 = outPtr (i32)
  const fnEcho = [
    ...vec([[1, I32]]),
    0x20, 0x01, // local.get len
    0x10, 0x00, // call alloc
    0x21, 0x02, // local.set outPtr
    // memory.copy(outPtr, ptr, len)
    0x20, 0x02, // dst = outPtr
    0x20, 0x00, // src = ptr
    0x20, 0x01, // n = len
    0xfc, 0x0a, 0x00, 0x00, // memory.copy
    // ((outPtr as u64) << 32) | (len as u64)
    0x20, 0x02, // local.get outPtr
    0xad, // i64.extend_i32_u
    0x42, 0x20, // i64.const 32
    0x86, // i64.shl
    0x20, 0x01, // local.get len
    0xad, // i64.extend_i32_u
    0x84, // i64.or
    0x0b,
  ];

  // Func 3: get_dealloc_count() -> i32
  const fnGetCount = [
    ...vec([]),
    0x41, 0x00,
    0x28, 0x02, 0x00,
    0x0b,
  ];

  const code = vec([
    [...uleb(fnAlloc.length), ...fnAlloc],
    [...uleb(fnDealloc.length), ...fnDealloc],
    [...uleb(fnEcho.length), ...fnEcho],
    [...uleb(fnGetCount.length), ...fnGetCount],
  ]);

  return new Uint8Array([
    0x00, 0x61, 0x73, 0x6d, // magic
    0x01, 0x00, 0x00, 0x00, // version
    ...section(1, types),
    ...section(3, funcs),
    ...section(5, memories),
    ...section(6, globals),
    ...section(7, exportsSec),
    ...section(10, code),
  ]);
}

test("UTF-8 JSON roundtrip and dealloc for request and response", async () => {
  const bytes = buildEchoWasmBytes();
  const { instance } = await WebAssembly.instantiate(bytes);
  const handle = createWasmAbiHandle(instance, "mock://echo.wasm");

  const payload = {
    text: "1.\u00A0Mai\u00A01827 — 45\u202F×\u202F60",
    umlauts: "äöüßÄÖÜ",
    count: 53,
  };
  const out = handle.callJson("echo", payload);
  assert.deepEqual(out, payload);
  assert.equal(handle.exports.get_dealloc_count(), 2);
});

test("throws clear error on missing target function", async () => {
  const { instance } = await WebAssembly.instantiate(buildEchoWasmBytes());
  const handle = createWasmAbiHandle(instance, "mock://echo.wasm");
  assert.throws(() => handle.callJson("does_not_exist", {}), /does_not_exist/);
});

test("throws clear error on missing ABI exports", async () => {
  const minimal = new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]);
  const { instance } = await WebAssembly.instantiate(minimal);
  assert.throws(() => createWasmAbiHandle(instance, "mock://empty.wasm"), /memory/);
});

test("loadWasmModule caches instances and clears failed loads", async () => {
  clearWasmCache();
  const bytes = buildEchoWasmBytes();
  let calls = 0;
  const fetchImpl = async () => {
    calls += 1;
    return new Response(bytes, {
      status: 200,
      headers: { "content-type": "application/wasm" },
    });
  };

  const a = await loadWasmModule("mock://cached.wasm", { fetchImpl });
  const b = await loadWasmModule("mock://cached.wasm", { fetchImpl });
  assert.equal(a, b);
  assert.equal(calls, 1);

  const c = await loadWasmModule("mock://cached.wasm", { fetchImpl, reload: true });
  assert.notEqual(a, c);
  assert.equal(calls, 2);

  let failCalls = 0;
  const failingFetch = async () => {
    failCalls += 1;
    return new Response("missing", { status: 404, statusText: "Not Found" });
  };
  await assert.rejects(() => loadWasmModule("mock://missing.wasm", { fetchImpl: failingFetch }));
  await assert.rejects(() => loadWasmModule("mock://missing.wasm", { fetchImpl: failingFetch }));
  assert.equal(failCalls, 2);
});

test("pluginAssetUrl builds valid normalized URL", () => {
  const url = pluginAssetUrl("mikrotypografie", "/mikrotypo.wasm");
  assert.match(url, /\/mikrotypografie\/mikrotypo\.wasm$/);
  assert.ok(
    url.startsWith("http://sm-plugin.localhost/") || url.startsWith("sm-plugin://localhost/"),
  );
  assert.throws(() => pluginAssetUrl("", "x.wasm"));
});
