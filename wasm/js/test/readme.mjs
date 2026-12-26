// Runs the example of README.md and compares its output with the text under "Output:".
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const root = new URL('..', import.meta.url).pathname;
const text = readFileSync(join(root, 'README.md'), 'utf8');
const code = /```js\n([\s\S]*?)```/.exec(text)[1].replace("'@ricemath/fortranio'", `'${join(root, 'index.js')}'`);
const want = /Output:\n\n```text\n([\s\S]*?)```/.exec(text)[1];
const dir = mkdtempSync(join(tmpdir(), 'fortranio-readme-'));
const file = join(dir, 'example.mjs');
writeFileSync(file, code);
const got = execFileSync('node', [file], { encoding: 'utf8' });
assert.equal(got, want);
console.log('readme example ok');
