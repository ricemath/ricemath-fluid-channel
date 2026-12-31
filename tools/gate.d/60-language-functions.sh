step "language functions: each language against the C header, and the header against the library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_fluid_channel_capi.so
