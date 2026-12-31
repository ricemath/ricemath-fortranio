step "Guide examples: Python calls and page results"
RICEMATH_FORTRANIO_LIB="$target_dir/debug/libricemath_fortranio_capi.so" \
    nice -n 10 cargo test --offline --locked -j 2 --test doc_examples guide_python_examples_match_page_results
