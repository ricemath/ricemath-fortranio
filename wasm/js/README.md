# @ricemath/fortranio

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

Read and write numbers and records as a Fortran program does, in a web page or in Node. The code is the Rust
library `ricemath-fortranio` built to WebAssembly. It has no dependency.

## What it does

- Reads a number from Fortran text: `1.5D3`, `1.5+3`, `inf`, and fixed fields with blanks, scale factor and `BN`/`BZ`.
- Gives the digits of a number, rounded as gfortran rounds (ties to even).
- Reads and writes records with a FORMAT such as `(I5,F8.3,A)`.

Files and the other parts of the library (list-directed input and output, NAMELIST, unformatted files, compare) are
not in this package yet.

## Install

```sh
npm install @ricemath/fortranio
```

The package is an ES module. It needs `fortranio.wasm`, which is in the package next to `index.js`.
Call `init()` once and wait for it. In a web page, `init()` fetches the file next to the module; you can also give
the bytes or a `Response`: `await init(await fetch(url))`.

## Example

```js
import { init, parseRealFree, formatWrite, formatRead, FortranioError } from '@ricemath/fortranio';

await init();
console.log(parseRealFree('1.5D3'));
console.log(formatWrite('(I5,F8.3,A)', [42, Math.PI, 'pi'], ['i4', 'r8', 'a']));
console.log(formatRead('(F6.2/F5.0)', ['1234', '12+3'], ['r8', 'r8']));
try {
  parseRealFree('abc');
} catch (e) {
  if (e instanceof FortranioError) console.log(e.kind, e.argument, e.position);
}
```

Output:

```text
1500
[ '   42   3.142pi' ]
[ 12.34, 12000 ]
bad-number text 0
```

## Values

Text is a `string`. A function that takes text also takes a `Uint8Array` of UTF-8 bytes. A real is a `number`.
An integer that can be above 2^53 is a `bigint` (`parseIntField`, `parseRadixField`, and the type `'i8'`).
A logical is a `boolean`. A complex is `[re, im]`.

A type list is an array of texts: `'i4'`, `'i8'`, `'r4'`, `'r8'`, `'c4'`, `'c8'`, `'l'`, and `'a'` followed by the
length for reading (`'a5'`).

## Errors

A function that gets input that Rust rejects throws a `FortranioError`. It has four fields:

- `kind`: `'bad-number'`, `'overflow'`, `'bad-logical'`, `'bad-format'`, `'limit'`, `'mismatch'`, `'no-data'`,
  `'unsupported'`, `'end-of-input'`, or `'bad-argument'` (the wrapper cannot use the argument).
- `argument`: the name of the argument, for example `text`, `format`, `records`, `kinds`, `values`.
- `reason`: a sentence.
- `position`: the byte offset in the input text.

The memory of a call is given back after each call, also after an error (`heldBytes()` is 0 between calls).

## Functions

| Function | Result |
|---|---|
| `init(source?)` | Promise; loads the WebAssembly file |
| `heldBytes()` | `number`; memory held between calls (0) |
| `parseRealFree(text)` | `number`; free-form real |
| `parseRealFreeF32(text)` | `number`; rounded once to `f32` |
| `parseRealField(text, w, d, scale?, blanks?)` | `number`; field `Fw.d`; `blanks` is `'null'` (BN) or `'zero'` (BZ) |
| `parseRealFieldF32(text, w, d, scale?, blanks?)` | `number`; rounded once to `f32` |
| `parseIntField(text, w, blanks?)` | `bigint`; field `Iw` |
| `parseRadixField(text, w, radix, blanks?)` | `bigint`; field `Bw`, `Ow` or `Zw` (radix 2, 8, 16) |
| `parseLogicalField(text, w)` | `boolean`; field `Lw` |
| `digitsFixed(x, d)` | `string`; `d` decimals |
| `digitsExp(x, n)` | `{ digits, exponent }`; `n` significant digits |
| `expandTabs(line)` | `string`; tabs to blanks |
| `trim(text)` | `string`; no blanks at the end |
| `formatRead(format, records, types)` | `Value[]`; read records with a FORMAT |
| `formatWrite(format, values, types)` | `string[]`; write values with a FORMAT |

Licence: MIT OR Apache-2.0.

## Release notes

- 0.1.0: first release. There is no published package yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
