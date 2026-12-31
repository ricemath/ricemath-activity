step "languages: each language has each function of the C header, or a reason or a gap line"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
nm --dynamic --defined-only --format=posix target/release/libricemath_activity_capi.so | python3 -I tools/check_language_functions.py --exports -
