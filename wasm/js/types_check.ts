// Type check of the public API: each line must compile (tsc --noEmit).
import { init, load, parseRealFree, parseIntField, digitsExp, formatRead, formatWrite, FortranioError, type Value } from './index.js';

const a: Promise<void> = init();
const a2: Promise<void> = load();
const b: number = parseRealFree('1.5');
const c: bigint = parseIntField('12', 2);
const d: { digits: string; exponent: number } = digitsExp(0.25, 2);
const e: Value[] = formatRead('(F6.2)', ['1234'], ['r8']);
const f: string[] = formatWrite('(I5)', [12], ['i4']);
const g = (x: unknown): string | undefined => (x instanceof FortranioError ? x.argument : undefined);
export { a, a2, b, c, d, e, f, g };
