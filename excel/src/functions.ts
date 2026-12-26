import * as fio from './engine.ts';
import { catalog } from './catalog.ts';
import { argError, toExcelError } from './errors.ts';

type Cell = string | number | boolean | Error;
type Matrix = Cell[][];
type Arg = unknown;

const MAX_SAFE = BigInt(Number.MAX_SAFE_INTEGER);

function isMatrix(a: Arg): a is unknown[][] {
  return Array.isArray(a);
}

function flat(a: Arg, name: string): unknown[] {
  if (!isMatrix(a)) return [a];
  const rows = a.filter((r) => Array.isArray(r) && r.length > 0);
  if (rows.length > 1 && rows.some((r) => r.length !== 1)) throw argError(name, 'expected one row or one column');
  return rows.flat();
}

function str(a: Arg, name: string): string {
  if (typeof a === 'string') return a;
  if (typeof a === 'number' || typeof a === 'boolean') return String(a);
  throw argError(name, 'expected text');
}

function int(a: Arg, name: string): number {
  if (typeof a !== 'number' || !Number.isFinite(a)) throw argError(name, 'expected a number', '#NUM!');
  return a;
}

function optInt(a: Arg, name: string, dflt: number): number {
  return a === undefined || a === null || a === '' ? dflt : int(a, name);
}

function optBlanks(a: Arg): fio.Blanks {
  if (a === undefined || a === null || a === '') return 'null';
  if (a === 'null' || a === 'zero' || a === 'BN' || a === 'BZ') return a;
  throw argError('blanks', 'expected "null" or "zero"');
}

function whole(v: bigint, name: string): number {
  if (v > MAX_SAFE || v < -MAX_SAFE) throw argError(name, 'the result is above 2^53 and Excel cannot hold it', '#NUM!');
  return Number(v);
}

// A function of scalars; a range in an argument gives an array of results (an error stays in its cell).
function lift(names: string[], f: (...a: Arg[]) => Cell): (...a: Arg[]) => Cell | Matrix {
  return (...args: Arg[]) => {
    const shapes = args.filter(isMatrix);
    const first = shapes[0];
    if (!first) {
      try { return f(...args); } catch (e) { throw toExcelError(e); }
    }
    const rows = first.length;
    const cols = first[0]?.length ?? 0;
    for (const s of shapes) {
      if (s.length !== rows || s.some((r) => r.length !== cols)) {
        throw argError(names[args.indexOf(s)] ?? 'range', 'the ranges have different sizes');
      }
    }
    return first.map((_, i) => Array.from({ length: cols }, (_c, j) => {
      const cell = args.map((a) => (isMatrix(a) ? a[i]?.[j] : a));
      try { return f(...cell); } catch (e) { return toExcelError(e); }
    }));
  };
}

/** The Excel functions, by their name in the catalog. */
export const functions: Record<string, (...a: Arg[]) => Cell | Matrix> = {
  READREAL: lift(['text'], (t) => fio.parseRealFree(str(t, 'text'))),
  READREAL32: lift(['text'], (t) => fio.parseRealFreeF32(str(t, 'text'))),
  READREALFIELD: lift(['text', 'w', 'd', 'scale', 'blanks'], (t, w, d, s, b) =>
    fio.parseRealField(str(t, 'text'), int(w, 'w'), int(d, 'd'), optInt(s, 'scale', 0), optBlanks(b))),
  READREALFIELD32: lift(['text', 'w', 'd', 'scale', 'blanks'], (t, w, d, s, b) =>
    fio.parseRealFieldF32(str(t, 'text'), int(w, 'w'), int(d, 'd'), optInt(s, 'scale', 0), optBlanks(b))),
  READINT: lift(['text', 'w', 'blanks'], (t, w, b) =>
    whole(fio.parseIntField(str(t, 'text'), int(w, 'w'), optBlanks(b)), 'text')),
  READRADIX: lift(['text', 'w', 'radix', 'blanks'], (t, w, r, b) =>
    whole(fio.parseRadixField(str(t, 'text'), int(w, 'w'), int(r, 'radix'), optBlanks(b)), 'text')),
  READLOGICAL: lift(['text', 'w'], (t, w) => fio.parseLogicalField(str(t, 'text'), int(w, 'w'))),
  DIGITSFIXED: lift(['x', 'd'], (x, d) => fio.digitsFixed(int(x, 'x'), int(d, 'd'))),
  DIGITSEXP: (x, n) => {
    try {
      const r = fio.digitsExp(int(x, 'x'), int(n, 'n'));
      return [[r.digits, r.exponent]];
    } catch (e) { throw toExcelError(e); }
  },
  EXPANDTABS: lift(['line'], (l) => fio.expandTabs(str(l, 'line'))),
  TRIMTEXT: lift(['text'], (t) => fio.trim(str(t, 'text'))),
  FORMATWRITE: (format, values, types) => {
    try {
      const v = flat(values, 'values');
      const k = flat(types, 'types').map((t) => str(t, 'types'));
      if (v.length !== k.length) throw argError('types', 'one type is needed for each value');
      const conv = v.map((x, i) => (k[i] === 'i8' && typeof x === 'number' ? BigInt(x) : x)) as fio.Value[];
      return fio.formatWrite(str(format, 'format'), conv, k).map((r) => [r]);
    } catch (e) { throw toExcelError(e); }
  },
  FORMATREAD: (format, record, types) => {
    try {
      const k = flat(types, 'types').map((t) => str(t, 'types'));
      const out = fio.formatRead(str(format, 'format'), [str(record, 'record')], k);
      return [out.map((v): Cell => {
        if (typeof v === 'bigint') return whole(v, 'record');
        if (Array.isArray(v)) return `${v[0]},${v[1]}`;
        return v;
      })];
    } catch (e) { throw toExcelError(e); }
  },
  FIXEDCOLUMNS: (record, widths) => {
    try {
      const w = flat(widths, 'widths').map((x) => int(x, 'widths'));
      if (w.some((x) => x < 1 || !Number.isInteger(x))) {
        throw argError('widths', 'each width must be a whole number of 1 or more', '#NUM!');
      }
      const out = fio.formatRead(`(${w.map((x) => `A${x}`).join(',')})`, [str(record, 'record')], w.map((x) => `a${x}`));
      return [out.map(String)];
    } catch (e) { throw toExcelError(e); }
  },
};

/** Tells the Office.js runtime the name of each function (does nothing outside Excel). */
export function associateAll(): void {
  if (typeof CustomFunctions === 'undefined') return;
  for (const e of catalog) CustomFunctions.associate(e.id, functions[e.id] as (...args: never[]) => unknown);
}
