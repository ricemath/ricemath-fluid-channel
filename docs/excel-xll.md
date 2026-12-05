# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. The add-in is never code-signed (owner decision D55). The owner builds
and distributes it. Calculations use the f64 C library over the Rust core.

## Which route

The Office.js add-in route, where available, serves Excel on the web, Mac and
Windows. The XLL serves Windows desktop Excel, needs no web server and avoids
web-call overhead for large sheets. Performance has not been benchmarked here.
Both routes use the same names, `FLUIDCHANNEL.<ID>`: load only one route at a time.
This checkout does not contain an Office.js add-in or its user guide.

## Functions

The table lists every registered Excel name and its arguments in order. Each
C function takes the corresponding f64 inputs followed by `out, detail`; see
[the C API](c-api.md). Excel returns a scalar number or an Excel error.

Use a consistent unit system in each call. In the table, L is length and T is
time: `depth`, `width`, `head`, `outlet_depth` and `dx` have units L;
`Q` is discharge (L³/T); `g` is acceleration (L/T²); `slope` and side slopes
are dimensionless; angles are radians. `n` is caller-supplied Manning roughness
(s/m^(1/3) in SI), `k` is its unit factor (1 SI, 1.486 US customary), `c` is the
Chezy coefficient (L^(1/2)/T), and `cd` is a dimensionless weir coefficient.
There are no design-code factors or coefficient tables.

`section` is a numeric five-cell range in row-major order:
`width, bottom_width, side_slope, diameter, kind`. A row or column works.
Set unused dimensions to zero. Depth is measured above the invert; side slope
is horizontal/vertical.

| `kind` | Section | Dimensions used |
|---|---|---|
| 0 | Rectangle | width (L) |
| 1 | Symmetric trapezoid | bottom_width (L), side_slope |
| 2 | Triangle | side_slope |
| 3 | Part-full circle | diameter (L) |

`culvert` is a numeric seven-cell range in row-major order:
`diameter, span, rise, length, n, entrance_loss, barrel`.
Dimensions and length have units L; entrance_loss is dimensionless.
Both barrels read length, n and entrance_loss. Unused dimensions should be zero.
These calls assume a full barrel under outlet control.

| `barrel` | Shape | Dimensions used |
|---|---|---|
| 0 | Circle | diameter |
| 1 | Box | span, rise |

For both step functions, the five reach fields are **separate scalar arguments**
`Q, n, slope, k, g`. For direct steps, `depths` is a numeric two-cell range
`depth_start, depth_end` (L), and `steps` is an integer from 1 through 4294967295.
For standard steps, `dx` is positive upstream for subcritical flow and negative
downstream for supercritical flow. Direct-step length is positive downstream.
Circular normal depth returns the smaller root when two roots exist.

| Excel name | Excel arguments (units as above) | C function | Result units |
|---|---|---|---|
| `FLUIDCHANNEL.FLOW_AREA` | `section, depth` | `rm_fluidchannel_flow_area` | L² |
| `FLUIDCHANNEL.WETTED_PERIMETER` | `section, depth` | `rm_fluidchannel_wetted_perimeter` | L |
| `FLUIDCHANNEL.TOP_WIDTH` | `section, depth` | `rm_fluidchannel_top_width` | L |
| `FLUIDCHANNEL.HYDRAULIC_RADIUS` | `section, depth` | `rm_fluidchannel_hydraulic_radius` | L |
| `FLUIDCHANNEL.CENTROID_DEPTH` | `section, depth` | `rm_fluidchannel_centroid_depth` | L |
| `FLUIDCHANNEL.FROUDE_NUMBER` | `section, depth, Q, g` | `rm_fluidchannel_froude_number` | dimensionless |
| `FLUIDCHANNEL.CRITICAL_DEPTH` | `section, Q, g` | `rm_fluidchannel_critical_depth` | L |
| `FLUIDCHANNEL.MANNING_DISCHARGE` | `section, depth, n, slope, k` | `rm_fluidchannel_manning_discharge` | L³/T |
| `FLUIDCHANNEL.CHEZY_DISCHARGE` | `section, depth, c, slope` | `rm_fluidchannel_chezy_discharge` | L³/T |
| `FLUIDCHANNEL.CRITICAL_SLOPE` | `section, Q, n, k, g` | `rm_fluidchannel_critical_slope` | dimensionless |
| `FLUIDCHANNEL.NORMAL_DEPTH` | `section, Q, n, slope, k` | `rm_fluidchannel_normal_depth` | L |
| `FLUIDCHANNEL.CHEZY_NORMAL_DEPTH` | `section, Q, c, slope` | `rm_fluidchannel_chezy_normal_depth` | L |
| `FLUIDCHANNEL.SPECIFIC_ENERGY` | `section, depth, Q, g` | `rm_fluidchannel_specific_energy` | L |
| `FLUIDCHANNEL.ALTERNATE_DEPTH` | `section, depth, Q, g` | `rm_fluidchannel_alternate_depth` | L |
| `FLUIDCHANNEL.SPECIFIC_FORCE` | `section, depth, Q, g` | `rm_fluidchannel_specific_force` | L³ |
| `FLUIDCHANNEL.SEQUENT_DEPTH` | `section, depth, Q, g` | `rm_fluidchannel_sequent_depth` | L |
| `FLUIDCHANNEL.JUMP_HEAD_LOSS` | `section, depth, Q, g` | `rm_fluidchannel_jump_head_loss` | L |
| `FLUIDCHANNEL.FRICTION_SLOPE` | `section, depth, Q, n, k` | `rm_fluidchannel_friction_slope` | dimensionless |
| `FLUIDCHANNEL.GVF_SLOPE` | `section, depth, Q, n, slope, k, g` | `rm_fluidchannel_gvf_slope` | dimensionless |
| `FLUIDCHANNEL.DIRECT_STEP_LENGTH` | `section, Q, n, slope, k, g, depths, steps` | `rm_fluidchannel_direct_step_length` | L |
| `FLUIDCHANNEL.STANDARD_STEP_DEPTH` | `section, Q, n, slope, k, g, depth, dx` | `rm_fluidchannel_standard_step_depth` | L |
| `FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE` | `width, head, cd, g` | `rm_fluidchannel_rectangular_weir_discharge` | L³/T |
| `FLUIDCHANNEL.V_NOTCH_WEIR_DISCHARGE` | `angle, head, cd, g` | `rm_fluidchannel_v_notch_weir_discharge` | L³/T |
| `FLUIDCHANNEL.BROAD_CRESTED_WEIR_DISCHARGE` | `width, head, cd, g` | `rm_fluidchannel_broad_crested_weir_discharge` | L³/T |
| `FLUIDCHANNEL.RECTANGULAR_WEIR_HEAD` | `width, Q, cd, g` | `rm_fluidchannel_rectangular_weir_head` | L |
| `FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS` | `culvert, Q, k, g` | `rm_fluidchannel_culvert_full_flow_loss` | L |
| `FLUIDCHANNEL.CULVERT_OUTLET_CONTROL_HEADWATER` | `culvert, Q, k, g, outlet_depth, slope` | `rm_fluidchannel_culvert_outlet_control_headwater` | L |

## Errors

`#NUM!` means invalid numeric input or no finite hydraulic result (`invalid_input`
or `no_value` in the C API). Examples include negative depth, an invalid enum,
a malformed or nonnumeric section range, a noninteger step count and an
unattainable circular discharge. `#VALUE!` represents other C errors, including
out-of-range requests and nonconvergence, or failure to coerce an Excel range.
Excel can reject scalar arguments before the UDF runs. The XLL returns only the
Excel error; use the C API when you need field names and detailed reasons.

## Build

Run from the repository root with mingw-w64, the Rust
`x86_64-pc-windows-gnu` target and wine installed. The full gate also requires
the other language toolchains it checks. Run the declared project gate:

```sh
nice -n 10 tools/gate.sh
```

The last line of a successful run is `GATE GREEN`. The XLL steps build the C
static library offline with Cargo `--locked -j 2 --release`, cross-compile the
XLL and harness, run static analysis, generate fixture results, and run the
harness. The add-in output is `target/xll/ricemath_fluidchannel.xll`.
The Windows C library is built with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-fluid-channel-capi
```

The gate asks `cargo rustc -- --print native-static-libs` for the target's
native link dependencies, then links `excel-xll/src/xll.c` with the static
library using `x86_64-w64-mingw32-gcc -static-libgcc -shared`.
There is no signing step or certificate placeholder in the build.

## Install and unblock (owner steps)

1. Build or obtain the XLL from a source you trust. Copy
   `ricemath_fluidchannel.xll` to a trusted folder that you will keep in place.
2. For a downloaded file, right-click the XLL in Windows Explorer, select
   **Properties**, tick **Unblock** if shown, and select **Apply**, then **OK**.
   Do this before adding the file to Excel. If Windows has not marked the file
   as downloaded, the Unblock checkbox may be absent.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. Select
   **Excel Add-ins** in the Manage list, then **Go > Browse**. Select the XLL,
   enable its checkbox and select **OK**.
4. Use the `FLUIDCHANNEL.*` functions in cells. Load only one add-in route.

The add-in is never signed (D55). Windows SmartScreen or Excel may warn about
an unsigned add-in. The owner must assess the file's origin before enabling it.
Unblocking does not sign the file or override an organization's add-in policy;
follow that policy if Excel still blocks loading. No certificate is needed to
build this XLL.

## The declarations

[excel-xll/src/xll_abi.h](../excel-xll/src/xll_abi.h) contains our own small
Excel C API declarations, written from interoperability facts in the public
reference recorded in [PROVENANCE.md](../PROVENANCE.md). No Microsoft SDK file
is in the tree or fetched by the build, and no SDK text or code was copied.
The declarations are repository code under **MIT OR Apache-2.0**; this does
not relicense Microsoft's reference documentation.

Compile-time size checks pin 64-bit pointers, the 32-byte `XLOPER12` size and
the type field at byte offset 24. The harness supplies the Excel callback and
checks registration names, types, help text and released Excel allocations.
These layout and harness checks do not replace a test in desktop Excel.

## Lint and tests

The gate uses GCC C11 with `-O2 -Wall -Wextra -Wpedantic -Werror`, plus:

```text
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

It runs clang-tidy with `excel-xll/.clang-tidy`, the Windows target and MinGW
headers, and cppcheck with `--platform=win64`, C11 and
`--enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr`.
An exception must be local, explain its reason and use
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
The document tests are included from the harness so the fixed gate build links
and analyzes them without a separate build step.

The harness runs under wine with prefix `target/xll/wine`, debug output disabled,
and the DLL overrides `mscoree,mshtml=`. From the repository root, after building
and generating `target/xll/fixture_results.tsv`, its command is:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_fluidchannel.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The replay checks every fixture row for the 27 registered f64 functions,
including errors, against the generated results and C calls. Other API functions
are unregistered and reported as skipped; f32 rows are skipped because this XLL
uses f64. The harness checks invalid structured inputs and integer step bounds.
[excel-xll/tests/docs.c](../excel-xll/tests/docs.c) also requires each registered
Excel id exactly once in the function table and compares the following example
block line by line, printing the first differing line on failure. A missing
file, marker, text fence or incomplete example fails the document check.

## Example

Put the numeric values `3, 0, 0, 0, 0` in cells A1:E1 for a rectangular
section 3 m wide. These three calls use geometry, energy and weir modules;
all lengths are metres, Q is m³/s and g is m/s². The final call has invalid depth.

```text
=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1)
=FLUIDCHANNEL.SPECIFIC_ENERGY(A1:E1, 1, 2, 9.81)
=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.5, 0.62, 9.81)
=FLUIDCHANNEL.FLOW_AREA(A1:E1, -1)
```

The harness prints the same calls through the exported UDFs with 12 significant
digits (`%.12g`); Excel's displayed precision depends on the cell format.

<!-- expected output of the XLL harness example -->
```text
FLUIDCHANNEL.FLOW_AREA = 3
FLUIDCHANNEL.SPECIFIC_ENERGY = 1.02265262204
FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE = 1.2945980071
FLUIDCHANNEL.FLOW_AREA (depth -1) = #NUM!
```
