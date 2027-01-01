# Benchmarks and batch calls

## Decision: this library has no batch call

This library reads and writes the text and binary files of Fortran programs,
compares outputs by their numbers, and replays recorded calls. It does not
compute a formula on a table of numbers. Its plain `f64` functions are parsers
and formatters: each takes text (or bytes) and a format, and returns a number,
a string or an error with a kind, a position and a reason. The work of such a
function is a scan of characters, not a fixed sequence of arithmetic steps.

So no function is chosen for a `<name>_batch` call, and `src/batch.rs` and
`tests/batch.rs` are not added. The reasons for each group of functions:

| Group | Decision | Reason |
|---|---|---|
| Read of a real, integer, radix or logical field (`parse_*`) | No batch call; not a SIMD candidate | The input is text of variable length. The work is a branchy scan of characters, and the result depends on the format. |
| Write of a field (`digits_fixed`, `digits_exp`, `format` write) | No batch call; not a SIMD candidate | The result is a string that is built by decimal digit generation. It needs `alloc` and has a different length for each element. |
| List, namelist and format reads | No batch call; not a SIMD candidate | The input is a whole text with its own grammar; an element depends on the text before it. |
| Unformatted records | No batch call; not a SIMD candidate | The work is a copy of bytes with a length marker and a byte-order swap. The cost is in memory and files. |
| Compare of outputs (`compare`) | No batch call; SIMD was not evaluated | It walks two parsed texts, and the main work is the parse. A sum over an array is not its main work. |

A batch call must write into a slice of the caller with no allocation. A
string result needs an allocation or a buffer of unknown size, so the rule
cannot hold for the functions above.

## Measured speed

This page states no speed: no benchmark was run for it. A speed is added only
after a run that measures it.
