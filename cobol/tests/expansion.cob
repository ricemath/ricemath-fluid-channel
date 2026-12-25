      *> Replays tests/data/shapes.tsv (parabola and compound sections)
      *> and tests/data/sediment.tsv through the C library with CALL,
      *> at the relative tolerance 1e-13 of the Rust tests. It also
      *> checks that one invalid input of each kind gives a status.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXPANSION.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT DATA-FILE ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD DATA-FILE.
       01 DATA-LINE PIC X(1000).
       WORKING-STORAGE SECTION.
       COPY FCCONST.
       COPY FCSTRUCT.
       01 WS-PATH PIC X(256).
       01 WS-FS PIC XX.
       01 FAILURES BINARY-LONG VALUE 0.
       01 ROWS BINARY-LONG VALUE 0.
       01 FLD-TABLE.
          05 FLD PIC X(100) OCCURS 12 TIMES.
       01 I BINARY-LONG.
       01 A-TABLE.
          05 A COMP-2 OCCURS 9 TIMES.
       01 Y COMP-2.
       01 O-VAL COMP-2.
       01 DIFF COMP-2.
       01 TOL COMP-2.
       01 REL COMP-2 VALUE 1.0E-13.
       01 STATUS-V BINARY-LONG.
       01 NAME-V PIC X(40).
       01 NUM-TXT PIC X(100).
       01 NUM-OUT COMP-2.
       01 MSG-LABEL PIC X(60).
       01 BAD-C COMP-2 VALUE -1.0.
       01 GOOD-D COMP-2 VALUE 1.0.
       01 GOOD-X COMP-2 VALUE 2.0.
       01 ZERO-V COMP-2 VALUE 0.
       PROCEDURE DIVISION.
           MOVE "../tests/data/shapes.tsv" TO WS-PATH
           PERFORM REPLAY-FILE
           MOVE "../tests/data/sediment.tsv" TO WS-PATH
           PERFORM REPLAY-FILE
           PERFORM CHECK-INVALID
           DISPLAY "expansion rows " ROWS ", failures " FAILURES
           IF ROWS NOT = 64 OR FAILURES > 0
               DISPLAY "FAIL"
               MOVE 1 TO RETURN-CODE
           ELSE
               MOVE 0 TO RETURN-CODE
               DISPLAY "PASS"
           END-IF
           STOP RUN.

       FAIL-PARA.
           ADD 1 TO FAILURES
           IF FAILURES <= 20
               DISPLAY "FAIL: " MSG-LABEL
           END-IF.

       PARSE-NUM.
           MOVE 0 TO NUM-OUT
           STRING FUNCTION TRIM(NUM-TXT) X"00" DELIMITED BY SIZE
               INTO NUM-TXT
           CALL "sscanf" USING BY REFERENCE NUM-TXT
               BY REFERENCE "%lf" & X"00" BY REFERENCE NUM-OUT.

       REPLAY-FILE.
           OPEN INPUT DATA-FILE
           IF WS-FS NOT = "00"
               MOVE "cannot open the data file" TO MSG-LABEL
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           PERFORM UNTIL WS-FS NOT = "00"
               READ DATA-FILE
               IF WS-FS = "00"
                   IF DATA-LINE(1:1) NOT = "#"
                      AND DATA-LINE(1:9) NOT = "function" & X"09"
                      AND DATA-LINE NOT = SPACES
                       PERFORM REPLAY-ROW
                   END-IF
               END-IF
           END-PERFORM
           CLOSE DATA-FILE.

       REPLAY-ROW.
           ADD 1 TO ROWS
           MOVE SPACES TO FLD-TABLE
           UNSTRING DATA-LINE DELIMITED BY X"09" INTO
               FLD(1) FLD(2) FLD(3) FLD(4) FLD(5) FLD(6) FLD(7)
               FLD(8) FLD(9) FLD(10) FLD(11) FLD(12)
           MOVE FLD(1) TO NAME-V
           MOVE FLD(1) TO MSG-LABEL
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 9
               MOVE 0 TO A(I)
               IF FLD(1 + I) NOT = "-" AND FLD(1 + I) NOT = SPACES
                   MOVE FLD(1 + I) TO NUM-TXT
                   PERFORM PARSE-NUM
                   MOVE NUM-OUT TO A(I)
               END-IF
           END-PERFORM
      *> The expected value is the last non-empty field.
           PERFORM VARYING I FROM 12 BY -1
               UNTIL I < 2 OR FLD(I) NOT = SPACES
               CONTINUE
           END-PERFORM
           MOVE FLD(I) TO NUM-TXT
           PERFORM PARSE-NUM
           MOVE NUM-OUT TO O-VAL
           INITIALIZE FC-ERROR-DETAIL
           MOVE 0 TO Y
           MOVE -1 TO STATUS-V
           PERFORM CALL-FUNCTION
           IF STATUS-V NOT = 0
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           COMPUTE DIFF = FUNCTION ABS(Y - O-VAL)
           COMPUTE TOL = REL * FUNCTION ABS(O-VAL)
           IF NOT DIFF <= TOL
               DISPLAY "  got " Y " want " O-VAL
               PERFORM FAIL-PARA
           END-IF.

       CALL-FUNCTION.
           EVALUATE NAME-V
           WHEN "parabola_area"
               CALL "rm_fluidchannel_parabola_area" USING
                   BY VALUE A(1) BY VALUE A(2)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "parabola_wetted_perimeter"
               CALL "rm_fluidchannel_parabola_wetted_perimeter" USING
                   BY VALUE A(1) BY VALUE A(2)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "parabola_top_width"
               CALL "rm_fluidchannel_parabola_top_width" USING
                   BY VALUE A(1) BY VALUE A(2)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "parabola_hydraulic_radius"
               CALL "rm_fluidchannel_parabola_hydraulic_radius" USING
                   BY VALUE A(1) BY VALUE A(2)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "compound_flow_area"
               CALL "rm_fluidchannel_compound_flow_area" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "compound_wetted_perimeter"
               CALL "rm_fluidchannel_compound_wetted_perimeter" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "compound_top_width"
               CALL "rm_fluidchannel_compound_top_width" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "compound_hydraulic_radius"
               CALL "rm_fluidchannel_compound_hydraulic_radius" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "compound_conveyance_dcm"
               CALL "rm_fluidchannel_compound_conveyance_dcm" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY VALUE A(7) BY VALUE A(8) BY VALUE A(9)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "compound_conveyance_scm"
               CALL "rm_fluidchannel_compound_conveyance_scm" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY VALUE A(7) BY VALUE A(8) BY VALUE A(9)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "shields_parameter"
               CALL "rm_fluidchannel_shields_parameter" USING
                   BY VALUE A(1) BY VALUE A(3) BY VALUE A(4)
                   BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "critical_shear_stress"
               CALL "rm_fluidchannel_critical_shear_stress" USING
                   BY VALUE A(2) BY VALUE A(3) BY VALUE A(4)
                   BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "bedload_mpm"
               CALL "rm_fluidchannel_bedload_mpm" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "bedload_eb"
               CALL "rm_fluidchannel_bedload_eb" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY VALUE A(7)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN OTHER
               DISPLAY "unknown function " NAME-V
           END-EVALUATE.

      *> One invalid input per family must give a status that is not 0.
       CHECK-INVALID.
           MOVE "parabola_area, c below 0" TO MSG-LABEL
           CALL "rm_fluidchannel_parabola_area" USING
               BY VALUE BAD-C BY VALUE GOOD-D
               BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = 0
               PERFORM FAIL-PARA
           END-IF
           MOVE "compound_flow_area, depth below 0" TO MSG-LABEL
           CALL "rm_fluidchannel_compound_flow_area" USING
               BY VALUE GOOD-X BY VALUE ZERO-V BY VALUE GOOD-D
               BY VALUE GOOD-X BY VALUE GOOD-X BY VALUE BAD-C
               BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = 0
               PERFORM FAIL-PARA
           END-IF
           MOVE "bedload_mpm, grain diameter 0" TO MSG-LABEL
           CALL "rm_fluidchannel_bedload_mpm" USING
               BY VALUE GOOD-D BY VALUE GOOD-D BY VALUE GOOD-X
               BY VALUE GOOD-D BY VALUE ZERO-V BY VALUE GOOD-X
               BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = 0
               PERFORM FAIL-PARA
           END-IF.
