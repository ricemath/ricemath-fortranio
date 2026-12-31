// @ricemath/fortranio: read and write Fortran number text, and FORMAT records. WebAssembly, no wasm-bindgen.

const KINDS = [
  null, 'bad-number', 'overflow', 'bad-logical', 'bad-format', 'limit',
  'mismatch', 'no-data', 'unsupported', 'end-of-input', 'bad-argument',
];

/** An error of a function: `kind`, `argument` (name of the argument), `reason`, `position` (byte offset). */
export class FortranioError extends Error {
  constructor(kind, argument, reason, position) {
    super(`${kind}: argument '${argument}': ${reason}`);
    this.name = 'FortranioError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
    this.position = position;
  }
}

const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8');
let wasm = null;

/** Loads the WebAssembly file. Call once, and wait for it, before any other function. */
export async function init(source) {
  if (wasm) return;
  let bytes = source;
  if (bytes === undefined) {
    const url = new URL('./fortranio.wasm', import.meta.url);
    if (typeof process !== 'undefined' && process.versions && process.versions.node) {
      const fs = await import('node:fs/promises');
      bytes = await fs.readFile(url);
    } else {
      bytes = await fetch(url);
    }
  }
  const module = typeof Response !== 'undefined' && bytes instanceof Response
    ? await WebAssembly.instantiateStreaming(bytes, {})
    : await WebAssembly.instantiate(bytes, {});
  wasm = (module.instance || module).exports;
}

/** Same as `init`: with no argument it loads fortranio.wasm next to this file. */
export const load = init;

/** Bytes of memory that the module holds for the input and result areas (0 between calls). */
export function heldBytes() {
  return wasm.held();
}

function bytesOf(x, name) {
  if (typeof x === 'string') return encoder.encode(x);
  if (x instanceof Uint8Array) return x;
  throw new FortranioError('bad-argument', name, 'expected a string or a Uint8Array', 0);
}

// Runs `call(...)` with the parts written to the input area. Gives the memory back also after an error.
function run(parts, call) {
  try {
    let total = 0;
    for (const p of parts) total += p.length;
    const at = wasm.input(total);
    let off = at;
    for (const p of parts) {
      new Uint8Array(wasm.memory.buffer, off, p.length).set(p);
      off += p.length;
    }
    const status = call();
    const out = new Uint8Array(wasm.memory.buffer, wasm.out_ptr(), wasm.out_len()).slice();
    if (status !== 0) {
      const nul = out.indexOf(0);
      throw new FortranioError(KINDS[status] || 'unknown', decoder.decode(out.subarray(0, nul)),
        decoder.decode(out.subarray(nul + 1)), wasm.err_position());
    }
    return out;
  } finally {
    wasm.release();
  }
}

function view(out) {
  return new DataView(out.buffer, out.byteOffset, out.byteLength);
}

function int(x, name) {
  if (!Number.isInteger(x)) throw new FortranioError('bad-argument', name, 'expected an integer', 0);
  return x;
}

function blanksOf(b) {
  if (b === undefined || b === 'null' || b === 'BN') return 0;
  if (b === 'zero' || b === 'BZ') return 1;
  throw new FortranioError('bad-argument', 'blanks', "expected 'null' or 'zero'", 0);
}

/** Free-form real (`1.5`, `1D3`, `1.5+3`, `inf`) to a number. */
export function parseRealFree(text) {
  const t = bytesOf(text, 'text');
  return view(run([t], () => wasm.parse_real_free(t.length))).getFloat64(0, true);
}

/** Like parseRealFree, rounded once to `f32` (the number is the `f32` value). */
export function parseRealFreeF32(text) {
  const t = bytesOf(text, 'text');
  return view(run([t], () => wasm.parse_real_free_f32(t.length))).getFloat32(0, true);
}

/** Real in a field of width `w` with `d` decimals (edit descriptor `Fw.d`), scale factor and blanks mode. */
export function parseRealField(text, w, d, scale = 0, blanks = 'null') {
  const t = bytesOf(text, 'text');
  const b = blanksOf(blanks);
  return view(run([t], () => wasm.parse_real_field(t.length, int(w, 'w'), int(d, 'd'), int(scale, 'scale'), b)))
    .getFloat64(0, true);
}

/** Like parseRealField, rounded once to `f32`. */
export function parseRealFieldF32(text, w, d, scale = 0, blanks = 'null') {
  const t = bytesOf(text, 'text');
  const b = blanksOf(blanks);
  return view(run([t], () => wasm.parse_real_field_f32(t.length, int(w, 'w'), int(d, 'd'), int(scale, 'scale'), b)))
    .getFloat32(0, true);
}

/** Integer in a field of width `w` (`Iw`). A `bigint`. */
export function parseIntField(text, w, blanks = 'null') {
  const t = bytesOf(text, 'text');
  const b = blanksOf(blanks);
  return view(run([t], () => wasm.parse_int_field(t.length, int(w, 'w'), b))).getBigInt64(0, true);
}

/** Unsigned integer in radix 2, 8 or 16 in a field of width `w` (`Bw`, `Ow`, `Zw`). A `bigint`. */
export function parseRadixField(text, w, radix, blanks = 'null') {
  const t = bytesOf(text, 'text');
  const b = blanksOf(blanks);
  return view(run([t], () => wasm.parse_radix_field(t.length, int(w, 'w'), int(radix, 'radix'), b)))
    .getBigUint64(0, true);
}

/** Logical in a field of width `w` (`Lw`). */
export function parseLogicalField(text, w) {
  const t = bytesOf(text, 'text');
  return run([t], () => wasm.parse_logical_field(t.length, int(w, 'w'))).at(0) === 1;
}

/** Correctly rounded digits of `x` with `d` decimals, as text (ties to even). */
export function digitsFixed(x, d) {
  return decoder.decode(run([], () => wasm.digits_fixed(Number(x), int(d, 'd'))));
}

/** `n` significant digits of `x`: `{ digits, exponent }`. */
export function digitsExp(x, n) {
  const out = run([], () => wasm.digits_exp(Number(x), int(n, 'n')));
  return { digits: decoder.decode(out.subarray(4)), exponent: view(out).getInt32(0, true) };
}

/** Replaces each tab of a source line by blanks up to the next multiple of 8 columns. */
export function expandTabs(line) {
  const t = bytesOf(line, 'line');
  return decoder.decode(run([t], () => wasm.expand_tabs(t.length)));
}

/** Removes the blanks at the end of the text. */
export function trim(text) {
  const t = bytesOf(text, 'text');
  return decoder.decode(run([t], () => wasm.trim(t.length)));
}

const esc = (s) => s.replace(/\\/g, '\\\\').replace(/\n/g, '\\n').replace(/\t/g, '\\t');
const unesc = (s) => s.replace(/\\(.?)/g, (_, c) => (c === 'n' ? '\n' : c === 't' ? '\t' : c));
const hex = (n, w) => n.toString(16).toUpperCase().padStart(w, '0');

function bits32(x) {
  const v = new DataView(new ArrayBuffer(4));
  v.setFloat32(0, x);
  return hex(v.getUint32(0), 8);
}

function bits64(x) {
  const v = new DataView(new ArrayBuffer(8));
  v.setFloat64(0, x);
  return hex(v.getBigUint64(0), 16);
}

function unbits32(s) {
  const v = new DataView(new ArrayBuffer(4));
  v.setUint32(0, parseInt(s, 16));
  return v.getFloat32(0);
}

function unbits64(s) {
  const v = new DataView(new ArrayBuffer(8));
  v.setBigUint64(0, BigInt(`0x${s}`));
  return v.getFloat64(0);
}

function encodeValue(type, v) {
  const bad = (why) => new FortranioError('bad-argument', 'values', why, 0);
  const base = /^a\d*$/.test(type) ? 'a' : type;
  switch (base) {
    case 'i4': case 'i8':
      if (typeof v !== 'number' && typeof v !== 'bigint') throw bad(`a ${type} value must be a number or a bigint`);
      if (typeof v === 'number' && !Number.isSafeInteger(v)) throw bad(`a ${type} value must be an integer`);
      return `${base}\t${v}`;
    case 'r4': return `r4\t${bits32(Number(v))}`;
    case 'r8': return `r8\t${bits64(Number(v))}`;
    case 'c4': case 'c8':
      if (!Array.isArray(v) || v.length !== 2) throw bad(`a ${type} value must be [re, im]`);
      return type === 'c4' ? `c4\t${bits32(v[0])}\t${bits32(v[1])}` : `c8\t${bits64(v[0])}\t${bits64(v[1])}`;
    case 'l': return `l\t${v ? 1 : 0}`;
    case 'a':
      if (typeof v !== 'string') throw bad('a text value must be a string');
      return `a\t${esc(v)}`;
    default: throw bad(`unknown type '${type}'; use i4 i8 r4 r8 c4 c8 l aN`);
  }
}

function decodeValue(line) {
  const p = line.split('\t');
  switch (p[0]) {
    case 'i4': return Number(p[1]);
    case 'i8': return BigInt(p[1]);
    case 'r4': return unbits32(p[1]);
    case 'r8': return unbits64(p[1]);
    case 'c4': return [unbits32(p[1]), unbits32(p[2])];
    case 'c8': return [unbits64(p[1]), unbits64(p[2])];
    case 'l': return p[1] === '1';
    default: return unesc(p.slice(1).join('\t'));
  }
}

/**
 * Reads records with a FORMAT, as Fortran does. `types` is an array of texts such as 'r8', 'i4', 'a5'.
 * Returns an array of values: number, bigint (for 'i8'), boolean, string, or [re, im].
 */
export function formatRead(format, records, types) {
  if (!Array.isArray(records)) throw new FortranioError('bad-argument', 'records', 'expected an array of strings', 0);
  if (!Array.isArray(types)) throw new FortranioError('bad-argument', 'types', 'expected an array of texts', 0);
  for (const r of records) {
    if (typeof r !== 'string') throw new FortranioError('bad-argument', 'records', 'expected an array of strings', 0);
  }
  const f = bytesOf(format, 'format');
  const k = encoder.encode(types.join(','));
  const r = encoder.encode(records.map(esc).join('\n'));
  const out = run([f, k, r], () => wasm.format_read(f.length, k.length, records.length, r.length));
  const text = decoder.decode(out);
  return text.split('\n').slice(0, -1).map(decodeValue);
}

/**
 * Writes values with a FORMAT. `types` names the type of each value ('r8', 'i4', 'l', 'a').
 * Returns an array of records (strings).
 */
export function formatWrite(format, values, types) {
  if (!Array.isArray(values) || !Array.isArray(types) || values.length !== types.length) {
    throw new FortranioError('bad-argument', 'types', 'expected an array of types with one type for each value', 0);
  }
  const f = bytesOf(format, 'format');
  const v = encoder.encode(values.map((x, i) => encodeValue(types[i], x)).join('\n'));
  const out = run([f, v], () => wasm.format_write(f.length, values.length, v.length));
  const text = decoder.decode(out);
  return text.split('\n').slice(0, -1).map(unesc);
}
