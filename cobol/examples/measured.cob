      *> Measured inputs: the same calls as the plain example, with a standard deviation per input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MEASURED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY FCCONST.
       COPY FCSTRUCT.
       COPY FCUDATA.
       01 SHOWN PIC -(5)9.9999999.
       PROCEDURE DIVISION.
           MOVE 3.0 TO FC-SECTION-WIDTH
           MOVE RM-FC-SECTION-RECTANGULAR TO FC-SECTION-KIND
      *> Depth 0.5 with a standard deviation of 0.01; the width is exact.
           MOVE 0.5 TO FC-U-X(1)
           MOVE 0 TO FC-U-STD(1)
           MOVE 0 TO FC-U-STD(2)
           MOVE 0.01 TO FC-U-STD(3)
           PERFORM FLOW-AREA-U
           MOVE FC-U-VALUE TO SHOWN
           DISPLAY "area " SHOWN " status " FC-U-STATUS
           MOVE FC-U-STD-DEV TO SHOWN
           DISPLAY "std_dev " SHOWN
           MOVE FC-U-GRAD(3) TO SHOWN
           DISPLAY "gradient depth " SHOWN
           PERFORM FC-NOTE-TEXT-U
           DISPLAY "note " FC-U-NOTE " " FUNCTION TRIM(FC-U-NOTE-TEXT)
      *> A negative deviation is an error that names std_dev.
           MOVE -0.01 TO FC-U-STD(3)
           PERFORM FLOW-AREA-U
           DISPLAY "error kind " FUNCTION MOD(FC-U-STATUS, 256) " field "
               FUNCTION TRIM(FC-DETAIL-FIELD(1:20))
      *> A depth whose two-standard-deviation interval leaves its range.
           MOVE 0.01 TO FC-U-X(1)
           MOVE 0.01 TO FC-U-STD(3)
           PERFORM FLOW-AREA-U
           PERFORM FC-NOTE-TEXT-U
           DISPLAY "status " FC-U-STATUS " note " FC-U-NOTE " "
               FUNCTION TRIM(FC-U-NOTE-TEXT)
      *> An invalid nominal depth keeps its plain error.
           MOVE -1.0 TO FC-U-X(1)
           PERFORM FLOW-AREA-U
           DISPLAY "error kind " FUNCTION MOD(FC-U-STATUS, 256) " field "
               FUNCTION TRIM(FC-DETAIL-FIELD(1:20))
           STOP RUN.
       COPY FCUPROC.
