#!/usr/bin/env bash
set -euo pipefail
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
node --test wasm/tests/number-forms.mjs
