step "Perl: CPAN archive made in a temporary folder, unpacked outside the repository, tested"
cpan_work=$(mktemp -d)
mkdir -p "$cpan_work/src" "$cpan_work/unpacked"
# Only the files of git and the new files that git does not ignore: no leftover of an earlier make.
git ls-files -co --exclude-standard perl | tar -cf - -T - | tar -xf - -C "$cpan_work/src" --strip-components=1
(
    cd "$cpan_work/src"
    perl Makefile.PL
    make distcheck
    make dist
    tar -xzf Math-RiceMath-FortranIo-*.tar.gz -C "$cpan_work/unpacked"
    cd "$cpan_work/unpacked"/Math-RiceMath-FortranIo-v*
    perl Makefile.PL
    RICEMATH_FORTRANIO_LIB="$target_dir/debug/libricemath_fortranio_capi.so" make test
)
rm -rf "$cpan_work"
