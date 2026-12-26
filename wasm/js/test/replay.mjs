// Replays the gfortran fixtures of tests/data under Node and checks errors and memory.
// Run: node wasm/js/test/replay.mjs (the gate builds fortranio.wasm first).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as f from '../index.js';

const data = (n) => readFileSync(new URL(`../../../tests/data/${n}`, import.meta.url), 'utf8').split('\n').filter(Boolean);
await f.init();

const bits64 = (x) => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0).toString(16).toUpperCase().padStart(16, '0'); };
const bits32 = (x) => { const v = new DataView(new ArrayBuffer(4)); v.setFloat32(0, x); return v.getUint32(0).toString(16).toUpperCase().padStart(8, '0'); };
const fromBits64 = (h) => { const v = new DataView(new ArrayBuffer(8)); v.setBigUint64(0, BigInt(`0x${h}`)); return v.getFloat64(0); };
const blanks = (m) => (m === 'Z' ? 'zero' : 'null');

let n = 0;
// `want(v)` checks a value; a line whose last field is ERR must throw a FortranioError.
function check(line, last, call, want) {
  if (last === 'ERR') {
    assert.throws(call, (e) => e instanceof f.FortranioError && e.reason.length > 0, line);
  } else {
    want(call());
  }
}
for (const line of data('numread.out')) {
  const p = line.split('|');
  const last = p[p.length - 1];
  n++;
  switch (p[0]) {
    case 'FREE': case 'FREE4': {
      const big = p[0] === 'FREE';
      check(line, last, () => (big ? f.parseRealFree(p[1]) : f.parseRealFreeF32(p[1])), (v) => {
        if (last === 'NAN') assert.ok(Number.isNaN(v), line);
        else assert.equal(big ? bits64(v) : bits32(v), last, line);
      });
      break;
    }
    case 'FIELD':
      check(line, last, () => f.parseRealField(p[5], +p[3], +p[4], +p[2], blanks(p[1])), (v) => {
        if (last === 'NAN') assert.ok(Number.isNaN(v), line);
        else assert.equal(bits64(v), last, line);
      });
      break;
    case 'INT':
      check(line, last, () => f.parseIntField(p[3], +p[2], blanks(p[1])), (v) => assert.equal(v, BigInt(last), line));
      break;
    case 'RADIX':
      check(line, last, () => f.parseRadixField(p[3], +p[2], +p[1]), (v) => assert.equal(v, BigInt(`0x${last}`), line));
      break;
    case 'LOGICAL':
      check(line, last, () => f.parseLogicalField(p[2], +p[1]), (v) => assert.equal(v, last === 'T', line));
      break;
    case 'FIXED':
      assert.equal(f.digitsFixed(fromBits64(p[1]), +p[2]), p[3].replace(/\.$/, ''), line);
      break;
    case 'EXP': {
      const r = f.digitsExp(fromBits64(p[1]), +p[2]);
      const [mant, exp] = p[3].split('E');
      assert.deepEqual([r.digits, r.exponent], [mant.replace('.', ''), Number(exp)], line);
      break;
    }
    default: assert.fail(line);
  }
}
assert.ok(n > 1000);
assert.equal(f.heldBytes(), 0);

// Writing with FORMAT: same cases as tests/format_write_oracle.rs.
const cases = [];
for (const line of data('fmtwrite.out')) {
  const p = line.split('|');
  const text = p.slice(3).join('|');
  if (p[2] === 'ERR') cases.push([p[0], p[1], null]);
  else if (p[2] === '1') cases.push([p[0], p[1], [text]]);
  else cases[cases.length - 1][2].push(text);
}
const tag = { I4: 'i4', I8: 'i8', R4: 'r4', R8: 'r8', L: 'l', A: 'a' };
let ok = 0;
for (const [fmt, spec, want] of cases) {
  const vals = [];
  const types = [];
  if (spec !== 'NONE') {
    for (const t of spec.split(';')) {
      const i = t.indexOf(':');
      const k = t.slice(0, i);
      const x = t.slice(i + 1);
      types.push(tag[k]);
      vals.push({ I4: () => Number(x), I8: () => BigInt(x), R4: () => { const v = new DataView(new ArrayBuffer(4)); v.setUint32(0, parseInt(x, 16)); return v.getFloat32(0); },
        R8: () => fromBits64(x), L: () => x === 'T', A: () => x }[k]());
    }
  }
  let got = null;
  try { got = f.formatWrite(`(${fmt})`, vals, types); } catch (e) { assert.ok(e instanceof f.FortranioError, `${fmt}: ${e}`); }
  assert.deepEqual(got, want, `${fmt} | ${spec}`);
  ok++;
}
assert.ok(ok > 1000);
assert.equal(f.heldBytes(), 0);

// Reading with FORMAT.
assert.deepEqual(f.formatRead('(F6.2/F5.0)', ['1234', '12+3'], ['r8', 'r8']), [12.34, 12000]);
assert.deepEqual(f.formatRead('(I3,A3,L2)', [' 12abc T'], ['i8', 'a3', 'l']), [12n, 'abc', true]);

// Errors name the argument and the reason, and memory is given back.
for (const [call, kind, arg] of [
  [() => f.parseRealFree('abc'), 'bad-number', 'text'],
  [() => f.parseIntField('99999999999999999999', 20), 'overflow', 'text'],
  [() => f.formatRead('(I5', ['1'], ['i4']), 'bad-format', 'format'],
  [() => f.formatRead('(I5)', ['1'], ['x9']), 'bad-argument', 'kinds'],
  [() => f.formatWrite('(I5)', ['a'], ['i4']), 'bad-argument', 'values'],
  [() => f.parseRealField('1', -1, 0), 'bad-argument', 'w'],
]) {
  assert.throws(call, (e) => {
    assert.ok(e instanceof f.FortranioError);
    assert.equal(e.kind, kind);
    assert.equal(e.argument, arg);
    assert.ok(e.reason.length > 0);
    return true;
  });
  assert.equal(f.heldBytes(), 0);
}

// Text and bigint edges.
assert.equal(f.parseIntField('9223372036854775807', 19), 9223372036854775807n);
assert.equal(f.trim('ab  '), 'ab');
assert.equal(f.expandTabs('\tx').length, 9);
assert.equal(f.parseRealFree(new TextEncoder().encode('2.5')), 2.5);
console.log(`replay ok: ${n} number lines, ${ok} write cases`);
