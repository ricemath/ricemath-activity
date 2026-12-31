step "assistant: public coverage, example results, question search and package resource"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" python3 tools/check_assistant.py pyrmathactivity --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" python3 tools/check_assistant.py pyrmathactivity
