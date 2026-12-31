step "Assistant: descriptions, examples and search questions"
PYTHONPATH=python RICEMATH_FORTRANIO_LIB="$target_dir/debug/libricemath_fortranio_capi.so" \
    python3 tools/check_assistant.py pyrmathfortranio --self-test
PYTHONPATH=python RICEMATH_FORTRANIO_LIB="$target_dir/debug/libricemath_fortranio_capi.so" \
    python3 tools/check_assistant.py pyrmathfortranio
