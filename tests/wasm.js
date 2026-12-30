// Runs the package built by `make wasm`: `node tests/wasm.js`
const assert = require("assert");
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const pkg = path.join(__dirname, "..", "pkg");
// The package is for `<script>`, and defines a global variable `wasm_bindgen`.
const script = fs.readFileSync(path.join(pkg, "cumin.js"), "utf8");
const wasm_bindgen = vm.runInThisContext(`${script}; wasm_bindgen`);
wasm_bindgen.initSync({ module: fs.readFileSync(path.join(pkg, "cumin_bg.wasm")) });
const { compile } = wasm_bindgen;

assert.strictEqual(compile("let x = 1; -x + 3"), "2");
assert.deepStrictEqual(
  JSON.parse(compile('struct S { x: Int, s: String = "日本\\n" } [S(1)]')),
  [{ x: 1, s: "日本\n" }]
);
assert.match(compile("1 / 0"), /^Error: eval failed/);
assert.match(compile("(1"), /^Error: Parsing stopped/);
assert.match(compile("$HOME"), /^Error: eval failed/);
console.log("ok");
