// Packs the npm package, installs the archive in a temporary folder outside the repository,
// calls load() with no argument, and checks one value and the file list of the archive.
// Needs wasm/js/fortranio.wasm (wasm/build-npm.sh). Run: node --test wasm/js/test/package.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const pkgDir = fileURLToPath(new URL('..', import.meta.url));
const results = fileURLToPath(new URL('../../../tests/data/numread.out', import.meta.url));
const run = (cmd, args, cwd, env = process.env) => execFileSync(cmd, args, { cwd, env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });

test('the archive installs and load() with no argument works', () => {
  const work = mkdtempSync(join(tmpdir(), 'fortranio-npm-'));
  // Keep npm's cache inside the test workspace, including on read-only home directories.
  const npm = (args, cwd) => run('npm', args, cwd, { ...process.env, npm_config_cache: join(work, 'cache') });
  const packed = JSON.parse(npm(['pack', '--json', '--pack-destination', work, '--ignore-scripts'], pkgDir))[0];
  const listed = packed.files.map((f) => f.path).sort();
  const allowed = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8')).files;
  assert.ok(listed.includes('fortranio.wasm'), 'the archive has the .wasm file');
  for (const f of listed) assert.ok(allowed.includes(f) || f === 'package.json', `file outside the list: ${f}`);
  for (const f of allowed) assert.ok(listed.includes(f), `missing from the archive: ${f}`);

  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"name":"app","private":true,"type":"module"}');
  npm(['install', '--offline', '--no-audit', '--no-fund', join(work, packed.filename)], app);

  // One value of the recorded gfortran results: the first FREE line.
  const line = readFileSync(results, 'utf8').split('\n').find((l) => l.startsWith('FREE|'));
  const [, text, bits] = line.split('|');
  writeFileSync(join(app, 'check.mjs'), `
    import { load, parseRealFree } from '@ricemath/fortranio';
    await load();
    const v = new DataView(new ArrayBuffer(8));
    v.setFloat64(0, parseRealFree(${JSON.stringify(text)}));
    console.log(v.getBigUint64(0).toString(16).toUpperCase().padStart(16, '0'));
  `);
  assert.equal(run('node', ['check.mjs'], app).trim(), bits);
});
