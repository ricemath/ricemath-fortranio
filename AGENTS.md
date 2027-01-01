# Repository rules

Read README.md and PLAN.md first. CLAUDE.md points here.
Keep the crate `no_std`; no unsafe code. The exception is `capi/`: it uses `unsafe` only at the C boundary, each time with a `// SAFETY:` comment. `wasm/` has no `unsafe` block; only the `#[unsafe(no_mangle)]` attribute of its exports. Licence: MIT OR Apache-2.0.
Copyright (c) 2026 Kevin J. Rice. Do not change the licence text.
Read only sources recorded in PROVENANCE.md; record each new source before using it.
Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose
licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one,
or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a
number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
Write "the formula is published in ..."; never write that a paper makes a work public domain.
A new public function comes with its entry in docs/bibliography/functions.toml and its method section in
docs/methods/. Run `python3 -I tools/bibliography.py --write`; the gate runs `--check`.
Do not read, download, run or copy Numerical Recipes, GSL or other GPL/LGPL code.
Write Rust code from the mathematics; never port upstream code.
Never type fixture values: generate them with tools/oracle/ generators.
A citation has a source, locator and read value (direct, via or none).
Write `missing` for any locator that was not read.
A row names its files and starts with a failing Rust test; keep changes scoped.
New files belong in folders. Use Rust tests; this crate has no pytest tests.
Generated reports go in docs/ (for example docs/validation-report.json), never the root.
Code and comments contain no private paths, hosts, secrets or development branches.
Do not publish or push. Keep tools/gate.sh green; its final line is GATE GREEN.
Run builds with nice -n 10 and cargo -j 2, --offline and --locked.
Run no other project's tests. Pin every CI action by its full commit hash.

## Lint

The crate has lint standard v1: the tables are in `[workspace.lints]` of Cargo.toml, the Clippy settings are in tools/lint/clippy.toml, and `tools/lint/check_lints.py` checks them (the gate runs it).
New code in src/ has no `[i]` index, no `unwrap`, no `panic` and no `#[allow]`.
An exception is an `expect` with a reason, and its line is in tools/lint/baseline.txt (`python3 -I tools/lint/check_lints.py --write` makes it).
A new Python file has no ruff finding (tools/lint/ruff.toml); the old findings are in tools/lint/ruff-baseline.toml.

## Rules of this library

These rules go before the rules above when the two differ.

Use `alloc` only behind the feature `alloc` (enabled by default); files need the feature `std`, which enables `alloc`. No dependency, `libm` included, except the shared number crate (alias `num_core`), whose checked copy is in
vendor/generated/num-core/: this library reads and writes numbers and computes nothing else. The uncertainty forms (`_u`) and the exact-number rules of the other ricemath libraries do not
apply here, because this library measures nothing. Do not ask for them.
A function that reads text or bytes never panics and never allocates more than the input justifies. An error has a kind,
a position and a reason.
The reference for text form is gfortran 15 or newer. The tests compile a Fortran program of this repository with it. The
gate needs gfortran; it is an error when it is missing. Never write the expected output from memory.
Do not read, run or copy the source of libgfortran, f2c or another Fortran runtime. The output of a compiled program is data.
A fetched document goes to docs/sources/ and is never in the package.
The Excel add-in is `excel/` (TypeScript, strict, eslint). Generate `excel/functions.json` and `excel/manifest.xml` with `node tools/gen_excel.mjs --write`; the gate runs `--check`. The gate needs `tsc` and `eslint`; it is an error when one is missing.
Each language is a folder of this repository. A language task may change its folder, tools/ and the files that it names.
README.md is for users of the library: plain words, examples that run, nothing about the development work.
The Ada port is in ada/ (native Ada 2022, no C code, `Long_Float`, `Real'Model_Epsilon` and never `Real'Epsilon`). Its tables come from tools/gen_ada_tables.py; warnings are errors. A public Rust function with no Ada function needs its name in back quotes on ada/README.md with the reason (`ada/tests/src/coverage_and_readme.adb` checks it); the gate builds the example of that page and compares its output.

The Go port is in go/ (standard library only; tables from tools/gen_go_tables.py). The gate runs tools/gate_go.sh (gofmt, go vet, golangci-lint with go/.golangci.yml, go test -race) and tools/test_gate_go.sh; it stops when a Go tool is missing.

The Perl package in `perl/` uses only FFI::Platypus (installed, never copied) to call capi/. No Rust or C code lives in perl/.

The Java package in `java/` (package `com.ricemath.fortranio`) uses only the Foreign Function and Memory API
(`--release 22`) to call capi/. No JNI, no third-party package, no Rust or C code lives in java/. Its tests are plain
Java programs with a `main`, run by tools/gate.sh.

The C# package in `csharp/` uses only source-generated P/Invoke (`LibraryImport`) to call capi/. No third-party package, no Rust or C code lives in csharp/. Build output goes under target/csharp/.

The folders `kotlin/`, `php/`, `swift/` and `vb/` each have a package, its tests, its page and its own `gate.sh` (tools/gate.sh runs it when it exists). A task of one language changes only its folder and its generator in tools/.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |
| the functions a language does not have yet | `tools/language_gaps/LANGUAGE.txt` (change only the file of your language, with `python3 -I tools/check_language_functions.py --write`) |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge conflict in tools/language_gaps.txt or in tools/language_gaps/: take the version of the base (when the base does not have the file,
`git rm` it), then run `python3 -I tools/check_language_functions.py --write`. Never join both sides: this brings back lines of finished functions.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.
`cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran. A Rust test that reads a joined file gets the text at
run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); it never uses `include_str!` or
`read_to_string` on a joined file. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal. A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
