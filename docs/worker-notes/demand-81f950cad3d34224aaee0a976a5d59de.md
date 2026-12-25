start: check state of branch vs task (fortran/cobol functions, gate, cobol user page)
built capi; checking cobol tests, then fortran funcs, cobol user page
plan: add 14 bindings to fortran plain module (re-exported by main), fortran/test/expansion.f90 + fpm.toml, then cobol README + check_pages LANGS + all pages Languages line + docs
installed fpm too old for -j/--build-dir; running plain fpm test (gate flags need newer fpm)
committed docs; next: run tools/gate.sh
