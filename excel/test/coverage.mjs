// Each public function of the wasm package has an Excel function, or its reason is written on the page.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { catalog, notForExcel } from '../src/catalog.ts';
import { functions } from '../src/functions.ts';

const dts = readFileSync(new URL('../../wasm/js/index.d.ts', import.meta.url), 'utf8');
const page = readFileSync(new URL('../README.md', import.meta.url), 'utf8');
const exported = [...dts.matchAll(/^export (?:function|class) (\w+)/gm)].map((m) => m[1]);
assert.ok(exported.length >= 15);
const used = new Set(catalog.map((e) => e.wasm));
for (const name of exported) {
  if (used.has(name)) continue;
  assert.ok(name in notForExcel, `${name}: no Excel function and no reason`);
  assert.ok(page.includes(`\`${name}\``) && page.includes(notForExcel[name]), `${name}: reason not on the page`);
}
for (const name of used) assert.ok(exported.includes(name), `${name}: not exported by the wasm package`);
assert.deepEqual(Object.keys(functions).sort(), catalog.map((e) => e.id).sort());
for (const e of catalog) {
  assert.ok(page.includes(`### \`${e.id}\``), `${e.id}: not on the page`);
  for (const p of e.params) assert.ok(page.includes(p.name), `${e.id}: parameter ${p.name}`);
}
// Not offered: the functions of the Rust library for files and for the compare of two ranges.
for (const word of ['unformatted files', 'compare']) assert.ok(page.toLowerCase().includes(word), `page must name: ${word}`);
console.log(`coverage ok: ${catalog.length} Excel functions, ${exported.length} wasm exports`);
