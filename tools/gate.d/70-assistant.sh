step "assistant: descriptions and search questions of each Python function"
PYTHONPATH=python RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so" python3 tools/check_assistant.py pyrmathfluidchannel --self-test
PYTHONPATH=python RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so" python3 tools/check_assistant.py pyrmathfluidchannel
