# fluidchannel for COBOL

Open-channel hydraulics from COBOL (GnuCOBOL 3 or later) through the C library. The copybooks are in
`copy/`, the examples in `examples/`, and `build.sh` builds and runs them from the repository root.

## Quick start

```cobol
       COPY FCCONST.
       COPY FCSTRUCT.
       ...
           MOVE 3.0 TO FC-SECTION-WIDTH
           MOVE RM-FC-SECTION-RECTANGULAR TO FC-SECTION-KIND
           CALL "rm_fluidchannel_flow_area" USING
               BY REFERENCE FC-SECTION BY VALUE DEPTH
               BY REFERENCE AREA-OUT BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
```

`examples/example.cob` is the full program. A status of 0 is success.

## How to read an error

A status other than 0 is an error kind. `FC-DETAIL-FIELD` names the argument and
`FC-DETAIL-REASON` gives the reason.

## Measured inputs and uncertainty

A measured call takes one standard deviation per input. Copy `FCUDATA` into WORKING-STORAGE,
copy `FCUPROC` after `STOP RUN`, and `PERFORM` the paragraph `<FUNCTION-NAME>-U`. The paragraph
calls the C `_propagate` function of the same name with the arrays passed by reference.

| Plain call | Measured call |
|---|---|
| `CALL "rm_fluidchannel_flow_area" USING BY REFERENCE FC-SECTION BY VALUE DEPTH BY REFERENCE AREA-OUT BY REFERENCE FC-ERROR-DETAIL RETURNING STATUS-V` | `MOVE 0.5 TO FC-U-X(1)`, `MOVE 0.01 TO FC-U-STD(3)`, `PERFORM FLOW-AREA-U` |

- `FC-U-X(1..)` hold the scalar inputs in plain argument order; the section, reach or culvert
  keeps its plain record.
- `FC-U-STD(1..)` hold one standard deviation per input in the order of the C header (section
  dimensions 1 and 2 first, then the scalar inputs). A zero is an exact input.
- Set `FC-U-CORR-USED` to 1 and fill `FC-U-CORR` (row-major N x N) for correlated inputs;
  otherwise the inputs are independent.
- Results: `FC-U-VALUE`, `FC-U-STD-DEV`, `FC-U-GRAD(1..N)`, `FC-U-NOTE` and `FC-U-STATUS`.
  A negative, infinite or NaN deviation is an error whose detail field is `std_dev`.
- Note access: `PERFORM FC-NOTE-TEXT-U` puts the text of `FC-U-NOTE` in `FC-U-NOTE-TEXT`, for
  example `near_limit: input 3` when the two-standard-deviation interval of an input leaves its
  range. The call still succeeds with a full result.

The plain calls do not change: their signatures, results, errors and dependencies stay as they
were. `examples/measured.cob` is the full program.
