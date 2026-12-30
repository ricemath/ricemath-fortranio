step "Languages: functions of the C header in each language"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports "$target_dir/debug/libricemath_fortranio_capi.so"
