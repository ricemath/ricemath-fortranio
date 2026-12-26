// Replays the gfortran fixtures of tests/data through the Excel functions, with the checks of the other bindings.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { init } from '../src/engine.ts';
import { functions as xl } from '../src/functions.ts';
import { ExcelError } from '../src/errors.ts';

const data = (n) => readFileSync(new URL(`../../tests/data/${n}`, import.meta.url), 'utf8').split('\n').filter(Boolean);
await init();
const dv = (n) => new DataView(new ArrayBuffer(n));
const bits64 = (x) => { const v = dv(8); v.setFloat64(0, x); return v.getBigUint64(0).toString(16).toUpperCase().padStart(16, '0'); };
const bits32 = (x) => { const v = dv(4); v.setFloat32(0, x); return v.getUint32(0).toString(16).toUpperCase().padStart(8, '0'); };
const fromBits64 = (h) => { const v = dv(8); v.setBigUint64(0, BigInt(`0x${h}`)); return v.getFloat64(0); };
const fromBits32 = (h) => { const v = dv(4); v.setUint32(0, parseInt(h, 16)); return v.getFloat32(0); };
const blanks = (m) => (m === 'Z' ? 'zero' : 'null');
const SAFE = BigInt(Number.MAX_SAFE_INTEGER);

function expectError(call, line) {
  assert.throws(call, (e) => e instanceof ExcelError && ['#VALUE!', '#NUM!'].includes(e.code) && /^\w+: /.test(e.message), line);
}
// `want` checks a result; an ERR line, or an integer that Excel cannot hold, must give an Excel error.
function check(line, last, call, want, whole = null) {
  if (last === 'ERR' || (whole !== null && (whole > SAFE || whole < -SAFE))) expectError(call, line);
  else want(call());
}
let n = 0;
for (const line of data('numread.out')) {
  const p = line.split('|');
  const last = p[p.length - 1];
  n++;
  const real = (big) => (v) => {
    if (last === 'NAN') assert.ok(Number.isNaN(v), line);
    else assert.equal(big ? bits64(v) : bits32(v), last, line);
  };
  switch (p[0]) {
    case 'FREE': check(line, last, () => xl.READREAL(p[1]), real(true)); break;
    case 'FREE4': check(line, last, () => xl.READREAL32(p[1]), real(false)); break;
    case 'FIELD': check(line, last, () => xl.READREALFIELD(p[5], +p[3], +p[4], +p[2], blanks(p[1])), real(true)); break;
    case 'INT':
      check(line, last, () => xl.READINT(p[3], +p[2], blanks(p[1])), (v) => assert.equal(v, Number(last), line),
        last === 'ERR' ? null : BigInt(last));
      break;
    case 'RADIX':
      check(line, last, () => xl.READRADIX(p[3], +p[2], +p[1]), (v) => assert.equal(v, Number(BigInt(`0x${last}`)), line),
        last === 'ERR' ? null : BigInt(`0x${last}`));
      break;
    case 'LOGICAL': check(line, last, () => xl.READLOGICAL(p[2], +p[1]), (v) => assert.equal(v, last === 'T', line)); break;
    case 'FIXED': assert.equal(xl.DIGITSFIXED(fromBits64(p[1]), +p[2]), p[3].replace(/\.$/, ''), line); break;
    case 'EXP': {
      const [mant, exp] = p[3].split('E');
      assert.deepEqual(xl.DIGITSEXP(fromBits64(p[1]), +p[2]), [[mant.replace('.', ''), Number(exp)]], line);
      break;
    }
    default: assert.fail(line);
  }
}
assert.ok(n > 1000);

// FORMAT writing: same cases as the other bindings.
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
  let skip = false;
  if (spec !== 'NONE') {
    for (const t of spec.split(';')) {
      const i = t.indexOf(':');
      const k = t.slice(0, i);
      const x = t.slice(i + 1);
      types.push(tag[k]);
      if (k === 'I8' && (BigInt(x) > SAFE || BigInt(x) < -SAFE)) skip = true; // Excel cannot hold it
      vals.push({ I4: () => Number(x), I8: () => Number(x), R4: () => fromBits32(x), R8: () => fromBits64(x), L: () => x === 'T', A: () => x }[k]());
    }
  }
  if (skip || types.length === 0) continue; // an empty range is not a call that Excel can make
  let got = null;
  try { got = xl.FORMATWRITE(`(${fmt})`, [vals], [types]).map((r) => r[0]); } catch (e) { assert.ok(e instanceof ExcelError, `${fmt}: ${e}`); }
  assert.deepEqual(got, want, `${fmt} | ${spec}`);
  ok++;
}
assert.ok(ok > 900);

// Reading with FORMAT, fixed columns and ranges.
assert.deepEqual(xl.FORMATREAD('(F6.2,I3)', '  1234 12', [['r8', 'i4']]), [[12.34, 12]]);
assert.deepEqual(xl.FIXEDCOLUMNS('abcdef', [[2, 4]]), [['ab', 'cdef']]);
assert.deepEqual(xl.READREALFIELD([['  1234'], ['  5678']], 6, 2), [[12.34], [56.78]]);
const mixed = xl.READREAL([['1.5', 'abc']]);
assert.equal(mixed[0][0], 1.5);
assert.ok(mixed[0][1] instanceof ExcelError && mixed[0][1].message.startsWith('text: '));

// Errors: code and argument name.
for (const [call, code, arg] of [
  [() => xl.READREAL('abc'), '#VALUE!', 'text'],
  [() => xl.READINT('99999999999999999999', 20), '#NUM!', 'text'],
  [() => xl.READREALFIELD('1', 'x', 0), '#NUM!', 'w'],
  [() => xl.READREALFIELD('1', 1, 0, 0, 'maybe'), '#VALUE!', 'blanks'],
  [() => xl.FORMATREAD('(I5', '1', [['i4']]), '#VALUE!', 'format'],
  [() => xl.FORMATWRITE('(I5)', [['a']], [['i4']]), '#VALUE!', 'values'],
  [() => xl.FIXEDCOLUMNS('abc', [[0]]), '#NUM!', 'widths'],
  [() => xl.READREAL([['1']], ), null, null],
]) {
  if (code === null) continue;
  assert.throws(call, (e) => e instanceof ExcelError && e.code === code && e.message.startsWith(`${arg}: `), `${code} ${arg}`);
}
console.log(`replay ok: ${n} number lines, ${ok} write cases`);
