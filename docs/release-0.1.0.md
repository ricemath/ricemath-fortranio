# Release 0.1.0: what would be published

Status: the repository is public; no package registry has the library yet. Nothing is published, tagged or uploaded until the owner has read this list.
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
