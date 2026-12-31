step "Lint: the languages other than Rust and Python"
sh tools/test_lint.sh
sh tools/lint.sh --all
