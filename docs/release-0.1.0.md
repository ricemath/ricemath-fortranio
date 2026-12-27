# Release 0.1.0: what would be published

Status: prepared, not published. Nothing is pushed, tagged or uploaded until the owner has read this list.
Every package file says 0.1.0 (`tests/release_versions.rs` fails when two differ). `Cargo.toml` still has
`publish = false`; the owner changes it by hand at the time of the release.

## Registries

| Registry | Package name | Workflow | Owner step | Tag | Check after release | If it fails |
| --- | --- | --- | --- | --- | --- | --- |
| crates.io (first) | `ricemath-fortranio` | `.github/workflows/release.yml` (trusted publishing) | Make the crates.io account, publish the first version by hand, then add the trusted publisher for this repository and the environment `crates-io`; set `publish = true` | `v0.1.0` | `cargo add ricemath-fortranio@0.1.0` in an empty project, build it | The workflow skips a version that is on crates.io; fix the cause and run it again on the same tag. A published version cannot change: yank it and release 0.1.1 |
| PyPI | `pyrmathfortranio` | no workflow yet (`wheels.yml` builds the wheels and does not publish) | Make the PyPI account and the project, make a trusted publisher or token; upload the wheels from the `wheels.yml` run by hand | `v0.1.0` | `pip install pyrmathfortranio==0.1.0` in a clean environment, run `python -m pyrmathfortranio --help` | Delete nothing; fix and upload again only for a missing file; for a bad file yank it and release 0.1.1 |
| npm | `@ricemath/fortranio` (wasm/js) and `@ricemath/fortranio-excel` (excel) | no workflow yet | Make the npm organisation `ricemath`; build `wasm/js/fortranio.wasm` and run `npm publish --access public` by hand, the WebAssembly package first | `v0.1.0` | `npm install @ricemath/fortranio@0.1.0` in an empty folder, run the example of its page | `npm deprecate` the bad version and release 0.1.1; do not unpublish |
| C library files | archives `ricemath-fortranio-capi-*` with `SHA256SUMS.txt` | `.github/workflows/c-release.yml` (attaches the archives to the tag release) | None for a registry; the tag makes a GitHub release with the archives (the owner decides if the repository is public first) | `v0.1.0` or `c-v0.1.0` | Download one archive, check it against `SHA256SUMS.txt`, link the example of `docs/c-api.md` | Run the workflow again on the tag (it uses `--clobber`); when an archive stays bad, delete the release by hand and tag 0.1.1 |
| Go | module `github.com/ricemath/ricemath-fortranio/go` | no workflow; Go reads the repository | Make the repository public; the tag for a module in a folder is `go/v0.1.0` | `go/v0.1.0` | `go get github.com/ricemath/ricemath-fortranio/go@v0.1.0` | Tag again as `go/v0.1.1`; a Go version cannot be changed |
| Ada | crate `ricemath_fortranio` (`ada/alire.toml`) | by hand | Make an Alire index pull request (outside this repository) | `v0.1.0` | `alr get ricemath_fortranio` | Fix the index entry; no change of the tag |

## Languages that are not published in 0.1.0

| Language | Reason |
| --- | --- |
| R (`rmricefortranio`) | CRAN has rules for compiled code and for the maintainer address (`r/DESCRIPTION` has a placeholder address); not ready |
| Perl, Java, C#, MATLAB and Octave, Fortran (fpm), COBOL | They load the C library. They have no registry account, no workflow and no tag; users take the files from the repository and the C archives |
| Excel XLL (`excel-xll/`) | A Windows add-in file; no signed build and no workflow yet |
| Kotlin, PHP, Swift, Visual Basic | The pages say that the package is in preparation |

## What becomes public with the repository

Checked with `git ls-files`, `git grep` and `git log --all` on 2026-12-27. No history is changed.

| Find | Where | Action for the owner |
| --- | --- | --- |
| Author e-mail `justanyone@gmail.com` in 1 commit by Kevin J. Rice | commit headers | Decide if it may be public; the other authors use `noreply@anthropic.com` and `*@localhost` / `*.invalid` addresses, with no real mailbox |
| A private path `/home/kevin/.local/share/ricemath-js-tools/node_modules` | commit `b5edac0` (a symlink `excel/node_modules`, tracked once; no longer tracked) | Decide if the commit may stay; it is a user name and a folder name, no secret |
| 92 files with names of worker notes (`docs/worker-notes/`) in the history, 1 in the tree (the notes of the run that wrote this file) | commit history | They are internal notes with run numbers and no secret; remove the tree file before the release if the owner wants |
| `docs/sources/datcom/` (11 sample decks and outputs, `namelist.pdf`) | tracked files | From the public report AFFDL-TR-79-3032 (marked "Approved for public release"), the distributor names the program public domain; `PROVENANCE.md` has the source and the hash. The owner confirms |
| `justanyone.com` home page link and the name Kevin J. Rice | page footers, `LICENSE-*`, `CITATION.cff` | Intended; the owner's choice |
| `r/DESCRIPTION` address `noreply@example.invalid`; `ada/alire.toml` address `ricemath@users.noreply.github.com` | package files | Placeholders; set the real addresses before CRAN or Alire |
| Secrets: keys, tokens, passwords | tree and history | None found. The workflows use `secrets.GITHUB_TOKEN` and trusted publishing, no stored token |
| Papers or code of other projects | tree | No GPL/LGPL code, no paid standard text. Third-party licence texts are in `NOTICE`; the only fetched document is the DATCOM set above |

## Pack list of the crate

`cargo package --list --offline --locked` for `ricemath-fortranio` 0.1.0. The `include` list of `Cargo.toml` has no
`tests/` folder: the test data and the gfortran test programs are for the repository, not for a user. The examples
are in the package.

```text
.cargo_vcs_info.json
CHANGELOG.md
CITATION.cff
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
NOTICE
PROVENANCE.md
README.md
examples/datcom_stats.rs
examples/replace-old-fortran/cases.rmcase
examples/replace-old-fortran/driver.F90
examples/replace-old-fortran/new_mean.rs
examples/replace-old-fortran/old_mean.f90
examples/replace-old-fortran/program.out
examples/replay/cases.rmcase
examples/replay/driver.F90
examples/replay/main.rs
examples/replay/port.rs
examples/replay/program.out
examples/replay/report.txt
examples/replay/tinterp.f
examples/unformatted_records.rs
src/capture.rs
src/compare.rs
src/datcom/input.rs
src/datcom/mod.rs
src/datcom/output.rs
src/datcom/schema.rs
src/fixed.rs
src/format/mod.rs
src/format/parse.rs
src/format/read.rs
src/format/write.rs
src/lib.rs
src/list.rs
src/namelist.rs
src/number.rs
src/unformatted.rs
src/value.rs
```
