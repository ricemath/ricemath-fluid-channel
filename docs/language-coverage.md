# Language coverage

Each language package gives the same functions as the C header. A few functions are not in every
language. This page lists them, each with its reason. The other missing functions are in
`tools/language_gaps.txt`, and the check `tools/check_language_functions.py` counts them.

| language | function | reason |
| --- | --- | --- |
| matlab | profile_class | the result is an integer code, and the MATLAB binding writes only real arrays |
| cobol | version | the function returns a C text pointer, and a COBOL program cannot read it |
| excel-xll | version | a worksheet function has no use for the library text, and the add-in shows its own version |
