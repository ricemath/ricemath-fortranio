// Runs the formulas of the example table in README.md and compares the results with the table.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { init } from '../src/engine.ts';
import { functions as xl } from '../src/functions.ts';

await init();
const text = readFileSync(new URL('../README.md', import.meta.url), 'utf8');
const table = /Example:\n\n([\s\S]*?)\n\n/.exec(text)[1].split('\n').slice(2);
const args = (s) => {
  const out = [];
  let cur = '';
  let q = false;
  for (const c of s) {
    if (c === '"') { q = !q; cur += c; } else if (c === ',' && !q) { out.push(cur); cur = ''; } else cur += c;
  }
  out.push(cur);
  return out.map((a) => { a = a.trim(); return a.startsWith('"') ? a.slice(1, -1) : a.startsWith('{') ? JSON.parse(`[${a.slice(1, -1).split(';').map((r) => `[${r}]`).join(',')}]`.replace(/'/g, '"')) : Number(a); });
};
let n = 0;
for (const row of table) {
  const cells = row.split('|').map((c) => c.trim()).filter(Boolean);
  const m = /^`=RICEMATH\.FORTRANIO\.(\w+)\((.*)\)`$/.exec(cells[0]);
  assert.ok(m, row);
  const got = xl[m[1]](...args(m[2]));
  const flatten = Array.isArray(got) ? got.flat().join(' ') : String(got);
  assert.equal(flatten, cells[1].replace(/^`|`$/g, ''), row);
  n++;
}
assert.ok(n >= 4);
console.log(`readme example ok: ${n} formulas`);
