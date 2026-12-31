import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';

const root = resolve(import.meta.dirname, '../..');

function runGate(mode) {
    const work = mkdtempSync(join(tmpdir(), 'fortranio-swift-gate-'));
    for (const dir of ['bin', 'swift', 'capi/include', 'tests/data', 'target/release']) {
        mkdirSync(join(work, dir), { recursive: true });
    }
    for (const file of ['swift/gate.sh', 'swift/README.md', 'capi/include/ricemath_fortranio.h', 'tests/data/numread.out']) {
        copyFileSync(join(root, file), join(work, file));
    }
    writeFileSync(join(work, 'target/release/libricemath_fortranio_capi.so'), '');
    const output = readFileSync(join(root, 'swift/README.md'), 'utf8').match(/Output:\n\n```text\n([\s\S]*?)```/)[1];
    writeFileSync(join(work, 'example.want'), output);
    writeFileSync(join(work, 'bin/cargo'), '#!/bin/sh\nexit 0\n');
    chmodSync(join(work, 'bin/cargo'), 0o755);
    writeFileSync(join(work, 'bin/swift'), `#!${process.execPath}
import { appendFileSync, chmodSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
const args = process.argv.slice(2);
appendFileSync('calls', JSON.stringify(args) + '\\n');
if (args[args.indexOf('--manifest-cache') + 1] !== 'none') {
    console.log("warning: 'swift': failed loading cached manifest: database is locked");
}
for (const option of ['--cache-path', '--config-path', '--security-path']) {
    const index = args.indexOf(option);
    if (index < 0 || !args[index + 1].startsWith(process.cwd() + '/target/swift/')) {
        console.log('warning: shared user directory is not writable');
    }
}
if (args.includes('--filter')) {
    console.log('rm_fortranio_zz_bulk_probe has no wrapper');
    process.exit(1);
}
if (args[0] === 'test') {
    if (process.env.PROBE_MODE === 'warning') console.log('warning: compiler diagnostic');
    if (process.env.PROBE_MODE === 'skipped') console.log('test skipped');
    console.log('Executed 1 test, with 0 failures');
} else {
    const dir = join(args[args.indexOf('--scratch-path') + 1], 'debug');
    mkdirSync(dir, { recursive: true });
    for (const name of ['RiceMathFortranIoExample', 'PageExample']) {
        const file = join(dir, name);
        writeFileSync(file, '#!/bin/sh\\ncat "' + process.cwd() + '/example.want"\\n');
        chmodSync(file, 0o755);
    }
}
`);
    chmodSync(join(work, 'bin/swift'), 0o755);
    const result = spawnSync('bash', [join(work, 'swift/gate.sh')], {
        cwd: work,
        env: { ...process.env, PATH: `${work}/bin:${process.env.PATH}`, PROBE_MODE: mode },
        encoding: 'utf8',
        timeout: 10000,
    });
    assert.ifError(result.error);
    return { ...result, calls: readFileSync(join(work, 'calls'), 'utf8').trim().split('\n').map(JSON.parse) };
}

test('Given a locked shared cache, when Swift gate runs, then every Swift command avoids it', () => {
    const result = runGate('clean');
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.calls.length, 4);
    for (const args of result.calls) {
        assert.equal(args[args.indexOf('--manifest-cache') + 1], 'none');
        for (const option of ['--cache-path', '--config-path', '--security-path']) {
            assert.ok(args.includes(option), `${args[0]} lacks ${option}`);
            assert.match(args[args.indexOf(option) + 1], /\/target\/swift\//);
        }
    }
    assert.match(result.stdout, /Swift: tests and example passed/);
    assert.doesNotMatch(result.stdout, /warning:/);
});

for (const mode of ['warning', 'skipped']) {
    test(`Given ${mode} output, when Swift gate runs, then it fails`, () => {
        const result = runGate(mode);
        assert.equal(result.status, 1, result.stdout + result.stderr);
        assert.match(result.stdout, /ERROR: warning or skipped test in the output/);
    });
}
