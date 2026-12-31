/** Name of the kind of an error. */
export type ErrorKind =
  | 'bad-number' | 'overflow' | 'bad-logical' | 'bad-format' | 'limit'
  | 'mismatch' | 'no-data' | 'unsupported' | 'end-of-input' | 'bad-argument';

/** How blanks inside a numeric field are read: 'null' is `BN` (the default), 'zero' is `BZ`. */
export type Blanks = 'null' | 'zero' | 'BN' | 'BZ';

/** A type name: 'i4', 'i8', 'r4', 'r8', 'c4', 'c8', 'l', or 'a' followed by the length (for example 'a5'). */
export type TypeName = string;

/** A value of a record: number, bigint ('i8'), boolean ('l'), string ('a'), or [re, im] ('c4', 'c8'). */
export type Value = number | bigint | boolean | string | [number, number];

/** The error of each function. */
export class FortranioError extends Error {
  constructor(kind: ErrorKind, argument: string, reason: string, position: number);
  readonly kind: ErrorKind;
  /** Name of the argument that Rust rejected. */
  readonly argument: string;
  readonly reason: string;
  /** Byte offset in the input text. */
  readonly position: number;
}

/** Loads the WebAssembly file; wait for it before any other call. Without `source` it reads fortranio.wasm next to this module. */
export function init(source?: BufferSource | Response): Promise<void>;
/** Same as `init`. */
export function load(source?: BufferSource | Response): Promise<void>;
/** Bytes of memory held for the input and result areas; 0 between calls. */
export function heldBytes(): number;

export function parseRealFree(text: string | Uint8Array): number;
export function parseRealFreeF32(text: string | Uint8Array): number;
export function parseRealField(text: string | Uint8Array, w: number, d: number, scale?: number, blanks?: Blanks): number;
export function parseRealFieldF32(text: string | Uint8Array, w: number, d: number, scale?: number, blanks?: Blanks): number;
export function parseIntField(text: string | Uint8Array, w: number, blanks?: Blanks): bigint;
export function parseRadixField(text: string | Uint8Array, w: number, radix: number, blanks?: Blanks): bigint;
export function parseLogicalField(text: string | Uint8Array, w: number): boolean;
export function digitsFixed(x: number, d: number): string;
export function digitsExp(x: number, n: number): { digits: string; exponent: number };
export function expandTabs(line: string | Uint8Array): string;
export function trim(text: string | Uint8Array): string;
export function formatRead(format: string | Uint8Array, records: string[], types: TypeName[]): Value[];
export function formatWrite(format: string | Uint8Array, values: Value[], types: TypeName[]): string[];
