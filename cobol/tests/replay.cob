      *> Replays every row of tests/fixtures/values.tsv through the
      *> C library with CALL. Then it checks other functions against
      *> related functions, and checks that bad input gives a status.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURE ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD FIXTURE.
       01 FIXTURE-LINE PIC X(4000).
       WORKING-STORAGE SECTION.
       COPY FCCONST.
       COPY FCSTRUCT.
       COPY FCSTRUCT32.
       COPY FCF32.
       01 WS-PATH PIC X(256) VALUE "../tests/fixtures/values.tsv".
       01 WS-ENV PIC X(256).
       01 WS-FS PIC XX.
       01 FAILURES BINARY-LONG VALUE 0.
       01 ROWS BINARY-LONG VALUE 0.
       01 VALUE-ROWS BINARY-LONG VALUE 0.
       01 ERROR-ROWS BINARY-LONG VALUE 0.
       01 EPS COMP-2 VALUE 2.220446049250313E-16.
       01 FLD-TABLE.
          05 FLD PIC X(300) OCCURS 16 TIMES.
       01 I BINARY-LONG.
       01 A-TABLE.
          05 A COMP-2 OCCURS 8 TIMES.
       01 Y COMP-2.
       01 CLASS-OUT BINARY-LONG.
       01 O-VAL COMP-2.
       01 SCALE-V COMP-2.
       01 K-VAL COMP-2.
       01 X-VAL COMP-2.
       01 TOL COMP-2.
       01 DIFF COMP-2.
       01 STATUS-V BINARY-LONG.
       01 KIND-V BINARY-LONG.
       01 NAME-V PIC X(40).
       01 NUM-TXT PIC X(300).
       01 NUM-OUT COMP-2.
       01 VARIANT-TXT PIC X(60).
       01 VKIND PIC X(8).
       01 VBODY PIC X(60).
       01 VSTEPS-TXT PIC X(20).
       01 VD1-TXT PIC X(30).
       01 VD2-TXT PIC X(30).
       01 D1 COMP-2.
       01 D2 COMP-2.
       01 STEPS BINARY-LONG UNSIGNED.
       01 EXP-KIND PIC X(20).
       01 EXP-FIELD PIC X(40).
       01 GOT-FIELD PIC X(40).
       01 LIT-0-001 COMP-2 VALUE 0.001.
       01 LIT-0-03 COMP-2 VALUE 0.03.
       01 LIT-0-3 COMP-2 VALUE 0.3.
       01 LIT-0-5 COMP-2 VALUE 0.5.
       01 LIT-0-58 COMP-2 VALUE 0.58.
       01 LIT-0-62 COMP-2 VALUE 0.62.
       01 LIT-1-0 COMP-2 VALUE 1.0.
       01 LIT-1-2 COMP-2 VALUE 1.2.
       01 LIT-1-5 COMP-2 VALUE 1.5.
       01 LIT-10-0 COMP-2 VALUE 10.0.
       01 LIT-1000-0 COMP-2 VALUE 1000.0.
       01 LIT-4-0 COMP-2 VALUE 4.0.
       01 LIT-40-0 COMP-2 VALUE 40.0.
       01 LIT-5-0 COMP-2 VALUE 5.0.
       01 NULL-DETAIL BINARY-DOUBLE VALUE 0.
       01 Q COMP-2.
       01 H COMP-2.
       01 E COMP-2.
       01 YC COMP-2.
       01 R COMP-2.
       01 NEG-ONE COMP-2 VALUE -1.
       01 G-STD COMP-2 VALUE 9.80665.
       01 MSG-LABEL PIC X(60).
       01 STATIONS.
          05 STATION COMP-2 OCCURS 3 TIMES.
       01 PROFILE-OUT.
          05 PROFILE-DEPTH COMP-2 OCCURS 3 TIMES.
       01 STATIONS-LEN BINARY-DOUBLE UNSIGNED VALUE 3.
       01 DEPTHS-LEN BINARY-DOUBLE UNSIGNED VALUE 3.
       01 F32-DEPTH COMP-1.
       01 F32-OUT COMP-1.
       01 F32-WIDTH COMP-1.
       01 F32-DISCHARGE COMP-1.
       01 CODE-OUT BINARY-LONG.
       01 NAME-PTR USAGE POINTER.
       01 NAME-TXT PIC X(40) BASED.
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT WS-ENV FROM ENVIRONMENT "RICEMATH_FIXTURE"
           IF WS-ENV NOT = SPACES
               MOVE WS-ENV TO WS-PATH
           END-IF
           PERFORM REPLAY-FIXTURE
           MOVE "../tests/data/culvert_inverse.tsv" TO WS-PATH
           PERFORM REPLAY-FIXTURE
           MOVE "../tests/data/profile_class.tsv" TO WS-PATH
           PERFORM REPLAY-FIXTURE
           PERFORM CHECK-RELATED
           PERFORM CHECK-ERRORS
           PERFORM CHECK-F32-AND-TEXT
           DISPLAY "fixture rows " ROWS ", value rows " VALUE-ROWS
               ", error rows " ERROR-ROWS ", failures " FAILURES
           IF ROWS < 2000 OR FAILURES > 0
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

      *> Text in NUM-TXT to NUM-OUT, exact, with the C function sscanf.
       PARSE-NUM.
           MOVE 0 TO NUM-OUT
           STRING FUNCTION TRIM(NUM-TXT) X"00" DELIMITED BY SIZE
               INTO NUM-TXT
           CALL "sscanf" USING BY REFERENCE NUM-TXT
               BY REFERENCE "%lf" & X"00" BY REFERENCE NUM-OUT.

      *> Variant such as trap/2/1.5@8 to VKIND, D1, D2, STEPS and the
      *> section and culvert structs.
       PARSE-VARIANT-TXT.
           MOVE SPACES TO VKIND VBODY VSTEPS-TXT VD1-TXT VD2-TXT
           MOVE 0 TO D1 D2 STEPS
           UNSTRING FUNCTION TRIM(VARIANT-TXT) DELIMITED BY "@"
               INTO VBODY VSTEPS-TXT
           IF VSTEPS-TXT NOT = SPACES
               COMPUTE STEPS = FUNCTION NUMVAL(VSTEPS-TXT)
           END-IF
           IF VBODY NOT = "-"
               UNSTRING VBODY DELIMITED BY "/"
                   INTO VKIND VD1-TXT VD2-TXT
               MOVE VD1-TXT TO NUM-TXT
               PERFORM PARSE-NUM
               MOVE NUM-OUT TO D1
               IF VD2-TXT NOT = SPACES
                   MOVE VD2-TXT TO NUM-TXT
                   PERFORM PARSE-NUM
                   MOVE NUM-OUT TO D2
               END-IF
           END-IF
           INITIALIZE FC-SECTION FC-CULVERT
           EVALUATE VKIND
               WHEN "rect"
                   MOVE D1 TO FC-SECTION-WIDTH
                   MOVE RM-FC-SECTION-RECTANGULAR TO FC-SECTION-KIND
               WHEN "trap"
                   MOVE D1 TO FC-SECTION-BOTTOM-WIDTH
                   MOVE D2 TO FC-SECTION-SIDE-SLOPE
                   MOVE RM-FC-SECTION-TRAPEZOIDAL TO FC-SECTION-KIND
               WHEN "tri"
                   MOVE D1 TO FC-SECTION-SIDE-SLOPE
                   MOVE RM-FC-SECTION-TRIANGULAR TO FC-SECTION-KIND
               WHEN "circ"
                   MOVE D1 TO FC-SECTION-DIAMETER FC-CULVERT-DIAMETER
                   MOVE RM-FC-SECTION-CIRCULAR TO FC-SECTION-KIND
                   MOVE RM-FC-BARREL-CIRCULAR TO FC-CULVERT-BARREL
               WHEN "box"
                   MOVE D1 TO FC-CULVERT-SPAN
                   MOVE D2 TO FC-CULVERT-RISE
                   MOVE RM-FC-BARREL-BOX TO FC-CULVERT-BARREL
           END-EVALUATE
           MOVE A(1) TO FC-REACH-DISCHARGE
           MOVE A(2) TO FC-REACH-N
           MOVE A(3) TO FC-REACH-SLOPE
           MOVE A(4) TO FC-REACH-K
           MOVE A(5) TO FC-REACH-G
           MOVE A(2) TO FC-CULVERT-LENGTH
           MOVE A(3) TO FC-CULVERT-N
           MOVE A(4) TO FC-CULVERT-ENTRANCE-LOSS.

      *> Call the function named in NAME-V with the arguments of the
      *> fixture row, in the order of the C header.
       CALL-FUNCTION.
           MOVE 0 TO Y
           MOVE -1 TO STATUS-V
           EVALUATE NAME-V
           WHEN "flow_area"
               CALL "rm_fluidchannel_flow_area" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "wetted_perimeter"
               CALL "rm_fluidchannel_wetted_perimeter" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "top_width"
               CALL "rm_fluidchannel_top_width" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "hydraulic_radius"
               CALL "rm_fluidchannel_hydraulic_radius" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "centroid_depth"
               CALL "rm_fluidchannel_centroid_depth" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "froude_number"
               CALL "rm_fluidchannel_froude_number" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "critical_depth"
               CALL "rm_fluidchannel_critical_depth" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "specific_energy"
               CALL "rm_fluidchannel_specific_energy" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "alternate_depth"
               CALL "rm_fluidchannel_alternate_depth" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "specific_force"
               CALL "rm_fluidchannel_specific_force" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "sequent_depth"
               CALL "rm_fluidchannel_sequent_depth" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "jump_head_loss"
               CALL "rm_fluidchannel_jump_head_loss" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "manning_discharge"
               CALL "rm_fluidchannel_manning_discharge" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3) BY VALUE A(4)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "chezy_discharge"
               CALL "rm_fluidchannel_chezy_discharge" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "critical_slope"
               CALL "rm_fluidchannel_critical_slope" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3) BY VALUE A(4)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "normal_depth"
               CALL "rm_fluidchannel_normal_depth" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3) BY VALUE A(4)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "chezy_normal_depth"
               CALL "rm_fluidchannel_chezy_normal_depth" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "friction_slope"
               CALL "rm_fluidchannel_friction_slope" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3) BY VALUE A(4)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "gvf_slope"
               CALL "rm_fluidchannel_gvf_slope" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3) BY VALUE A(4) BY VALUE A(5)
                   BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "standard_step_depth"
               CALL "rm_fluidchannel_standard_step_depth" USING
                   BY REFERENCE FC-SECTION BY REFERENCE FC-REACH
                   BY VALUE A(6) BY VALUE A(7)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "direct_step_length"
               CALL "rm_fluidchannel_direct_step_length" USING
                   BY REFERENCE FC-SECTION BY REFERENCE FC-REACH
                   BY VALUE A(6) BY VALUE A(7) BY VALUE STEPS
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "rectangular_weir_discharge"
               CALL "rm_fluidchannel_rectangular_weir_discharge"
                   USING BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "v_notch_weir_discharge"
               CALL "rm_fluidchannel_v_notch_weir_discharge"
                   USING BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "broad_crested_weir_discharge"
               CALL "rm_fluidchannel_broad_crested_weir_discharge"
                   USING BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "rectangular_weir_head"
               CALL "rm_fluidchannel_rectangular_weir_head"
                   USING BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "culvert_full_flow_loss"
               CALL "rm_fluidchannel_culvert_full_flow_loss" USING
                   BY REFERENCE FC-CULVERT BY VALUE A(1) BY VALUE A(5)
                   BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "culvert_outlet_control_headwater"
               CALL "rm_fluidchannel_culvert_outlet_control_headwater"
                   USING BY REFERENCE FC-CULVERT BY VALUE A(1)
                   BY VALUE A(5) BY VALUE A(6) BY VALUE A(7)
                   BY VALUE A(8)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "culvert_full_flow_discharge"
               CALL "rm_fluidchannel_culvert_full_flow_discharge" USING
                   BY REFERENCE FC-CULVERT BY VALUE A(1) BY VALUE A(5)
                   BY VALUE A(6)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "culvert_outlet_control_discharge"
               CALL "rm_fluidchannel_culvert_outlet_control_discharge"
                   USING BY REFERENCE FC-CULVERT BY VALUE A(1)
                   BY VALUE A(5) BY VALUE A(6) BY VALUE A(7)
                   BY VALUE A(8)
                   BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "profile_class"
               CALL "rm_fluidchannel_profile_class" USING
                   BY REFERENCE FC-SECTION BY VALUE A(1) BY VALUE A(2)
                   BY VALUE A(3) BY VALUE A(4) BY VALUE A(5)
                   BY VALUE A(6)
                   BY REFERENCE CLASS-OUT BY REFERENCE FC-ERROR-DETAIL
                   RETURNING STATUS-V
               MOVE CLASS-OUT TO Y
           WHEN OTHER
               MOVE "unknown function" TO MSG-LABEL
               PERFORM FAIL-PARA
           END-EVALUATE.

       REPLAY-FIXTURE.
           OPEN INPUT FIXTURE
           IF WS-FS NOT = "00"
               MOVE "cannot open the fixture file" TO MSG-LABEL
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           PERFORM UNTIL WS-FS NOT = "00"
               READ FIXTURE
               IF WS-FS = "00"
                   IF FIXTURE-LINE(1:1) NOT = "#"
                      AND FIXTURE-LINE(1:9) NOT = "function" & X"09"
                      AND FIXTURE-LINE NOT = SPACES
                       PERFORM REPLAY-ROW
                   END-IF
               END-IF
           END-PERFORM
           CLOSE FIXTURE.

       REPLAY-ROW.
           ADD 1 TO ROWS
           MOVE SPACES TO FLD-TABLE
           UNSTRING FIXTURE-LINE DELIMITED BY X"09" INTO
               FLD(1) FLD(2) FLD(3) FLD(4) FLD(5) FLD(6) FLD(7)
               FLD(8) FLD(9) FLD(10) FLD(11) FLD(12) FLD(13) FLD(14)
               FLD(15) FLD(16)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
               MOVE 0 TO A(I)
               IF FLD(2 + I) NOT = "-"
                   MOVE FLD(2 + I) TO NUM-TXT
                   PERFORM PARSE-NUM
                   MOVE NUM-OUT TO A(I)
               END-IF
           END-PERFORM
           MOVE FLD(1) TO NAME-V
           MOVE FLD(2) TO VARIANT-TXT
           MOVE FLD(1) TO MSG-LABEL
           PERFORM PARSE-VARIANT-TXT
           INITIALIZE FC-ERROR-DETAIL
           PERFORM CALL-FUNCTION
           MOVE SPACES TO MSG-LABEL
           STRING FUNCTION TRIM(FLD(1)) " " FUNCTION TRIM(FLD(2))
               DELIMITED BY SIZE INTO MSG-LABEL
           IF FLD(11) NOT = "-"
               PERFORM CHECK-ERROR-ROW
           ELSE
               PERFORM CHECK-VALUE-ROW
           END-IF.

       CHECK-ERROR-ROW.
           ADD 1 TO ERROR-ROWS
           MOVE SPACES TO EXP-KIND EXP-FIELD
           UNSTRING FLD(11) DELIMITED BY ":" INTO EXP-KIND EXP-FIELD
           IF STATUS-V = 0
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           CALL "rm_fluidchannel_error_kind" USING
               BY VALUE STATUS-V RETURNING KIND-V
           EVALUATE FUNCTION TRIM(EXP-KIND)
               WHEN "InvalidInput"
                   IF KIND-V NOT = RM-FC-INVALID-INPUT
                       PERFORM FAIL-PARA
                   END-IF
               WHEN "OutOfRange"
                   IF KIND-V NOT = RM-FC-OUT-OF-RANGE
                       PERFORM FAIL-PARA
                   END-IF
               WHEN "NoValue"
                   IF KIND-V NOT = RM-FC-NO-VALUE
                       PERFORM FAIL-PARA
                   END-IF
           END-EVALUATE
           IF EXP-FIELD NOT = SPACES
               MOVE SPACES TO GOT-FIELD
               UNSTRING FC-DETAIL-FIELD DELIMITED BY X"00"
                   INTO GOT-FIELD
               IF GOT-FIELD NOT = EXP-FIELD
                   STRING "field " FUNCTION TRIM(MSG-LABEL)
                       " got " FUNCTION TRIM(GOT-FIELD)
                       DELIMITED BY SIZE INTO MSG-LABEL
                   PERFORM FAIL-PARA
               END-IF
           END-IF.

       CHECK-VALUE-ROW.
           ADD 1 TO VALUE-ROWS
           IF STATUS-V NOT = 0
               PERFORM FAIL-PARA
               EXIT PARAGRAPH
           END-IF
           MOVE FLD(12) TO NUM-TXT
           PERFORM PARSE-NUM
           MOVE NUM-OUT TO O-VAL
           MOVE FLD(14) TO NUM-TXT
           PERFORM PARSE-NUM
           MOVE NUM-OUT TO SCALE-V
           MOVE FLD(15) TO NUM-TXT
           PERFORM PARSE-NUM
           MOVE NUM-OUT TO K-VAL
           COMPUTE TOL = K-VAL * EPS * SCALE-V
           COMPUTE DIFF = FUNCTION ABS(Y - O-VAL)
           IF NOT DIFF <= TOL
               DISPLAY "  got " Y " want " O-VAL
               PERFORM FAIL-PARA
           END-IF
           IF FLD(16) NOT = "-"
               MOVE FLD(16) TO NUM-TXT
               PERFORM PARSE-NUM
               MOVE NUM-OUT TO X-VAL
               COMPUTE DIFF = FUNCTION ABS(Y - X-VAL)
               COMPUTE TOL = K-VAL * EPS * SCALE-V
                   + FUNCTION ABS(X-VAL - O-VAL)
               IF NOT DIFF <= TOL
                   STRING "route X " FUNCTION TRIM(MSG-LABEL)
                       DELIMITED BY SIZE INTO MSG-LABEL
                   PERFORM FAIL-PARA
               END-IF
           END-IF.

      *> Functions that the fixture does not list, against the C
      *> result of a related function.
       CHECK-RELATED.
           INITIALIZE FC-SECTION FC-REACH FC-CULVERT FC-ERROR-DETAIL
           MOVE 3.0 TO FC-SECTION-WIDTH
           MOVE RM-FC-SECTION-RECTANGULAR TO FC-SECTION-KIND
      *>   Manning roughness inverts Manning discharge.
           CALL "rm_fluidchannel_manning_discharge" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-0 BY VALUE LIT-0-03
               BY VALUE LIT-0-001 BY VALUE LIT-1-0
               BY REFERENCE Q BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "manning_discharge" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           CALL "rm_fluidchannel_manning_roughness" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-0 BY VALUE Q
               BY VALUE LIT-0-001 BY VALUE LIT-1-0
               BY REFERENCE R BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "manning_roughness" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           COMPUTE DIFF = FUNCTION ABS(R - 0.03)
           IF DIFF > 1.0E-9 PERFORM FAIL-PARA END-IF
      *>   Chezy coefficient inverts Chezy discharge.
           CALL "rm_fluidchannel_chezy_discharge" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-0 BY VALUE LIT-40-0
               BY VALUE LIT-0-001
               BY REFERENCE Q BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           CALL "rm_fluidchannel_chezy_coefficient" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-0 BY VALUE Q
               BY VALUE LIT-0-001
               BY REFERENCE R BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "chezy_coefficient" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           COMPUTE DIFF = FUNCTION ABS(R - 40.0)
           IF DIFF > 1.0E-7 PERFORM FAIL-PARA END-IF
      *>   Minimum specific energy is the energy at critical depth.
           CALL "rm_fluidchannel_critical_depth" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-4-0 BY VALUE G-STD
               BY REFERENCE YC BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           CALL "rm_fluidchannel_specific_energy" USING
               BY REFERENCE FC-SECTION BY VALUE YC BY VALUE LIT-4-0
               BY VALUE G-STD
               BY REFERENCE E BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           CALL "rm_fluidchannel_minimum_specific_energy" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-4-0 BY VALUE G-STD
               BY REFERENCE H BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "minimum_specific_energy" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           COMPUTE DIFF = FUNCTION ABS(H - E)
           IF DIFF > 1.0E-7 PERFORM FAIL-PARA END-IF
      *>   Discharge at a depth and its energy returns the discharge.
           CALL "rm_fluidchannel_specific_energy" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-2 BY VALUE LIT-5-0
               BY VALUE G-STD
               BY REFERENCE E BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           CALL "rm_fluidchannel_energy_discharge" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-2 BY VALUE E
               BY VALUE G-STD
               BY REFERENCE Q BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "energy_discharge" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           COMPUTE DIFF = FUNCTION ABS(Q - 5.0)
           IF DIFF > 1.0E-7 PERFORM FAIL-PARA END-IF
           CALL "rm_fluidchannel_max_discharge_at_energy" USING
               BY REFERENCE FC-SECTION BY VALUE E BY VALUE G-STD
               BY REFERENCE Q BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "max_discharge_at_energy" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           IF Q < 4.9999999 PERFORM FAIL-PARA END-IF
      *>   Shear stress is density * g * hydraulic radius * slope.
           CALL "rm_fluidchannel_hydraulic_radius" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-0
               BY REFERENCE R BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           CALL "rm_fluidchannel_mean_boundary_shear_stress" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-0 BY VALUE LIT-0-001
               BY VALUE LIT-1000-0 BY VALUE G-STD
               BY REFERENCE Q BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "mean_boundary_shear_stress" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           COMPUTE DIFF = FUNCTION ABS
               (Q - 1000.0 * G-STD * R * 0.001)
           IF DIFF > 1.0E-8 PERFORM FAIL-PARA END-IF
      *>   Weir head functions invert the discharge functions.
           CALL "rm_fluidchannel_trapezoidal_weir_discharge" USING
               BY VALUE LIT-1-0 BY VALUE LIT-0-5 BY VALUE LIT-0-3 BY VALUE LIT-0-62
               BY VALUE G-STD
               BY REFERENCE Q BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "trapezoidal_weir_discharge" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           CALL "rm_fluidchannel_trapezoidal_weir_head" USING
               BY VALUE LIT-1-0 BY VALUE LIT-0-5 BY VALUE Q BY VALUE LIT-0-62
               BY VALUE G-STD
               BY REFERENCE H BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "trapezoidal_weir_head" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           COMPUTE DIFF = FUNCTION ABS(H - 0.3)
           IF DIFF > 1.0E-9 PERFORM FAIL-PARA END-IF
           CALL "rm_fluidchannel_v_notch_weir_discharge" USING
               BY VALUE LIT-1-5 BY VALUE LIT-0-3 BY VALUE LIT-0-58 BY VALUE G-STD
               BY REFERENCE Q BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           CALL "rm_fluidchannel_v_notch_weir_head" USING
               BY VALUE LIT-1-5 BY VALUE Q BY VALUE LIT-0-58 BY VALUE G-STD
               BY REFERENCE H BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "v_notch_weir_head" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           COMPUTE DIFF = FUNCTION ABS(H - 0.3)
           IF DIFF > 1.0E-9 PERFORM FAIL-PARA END-IF
      *>   A profile with array arguments: first depth is the start.
           MOVE 10.0 TO STATION(1)
           MOVE 20.0 TO STATION(2)
           MOVE 30.0 TO STATION(3)
           MOVE 2.0 TO FC-REACH-DISCHARGE
           MOVE 0.03 TO FC-REACH-N
           MOVE 0.001 TO FC-REACH-SLOPE
           MOVE 1.0 TO FC-REACH-K
           MOVE G-STD TO FC-REACH-G
           CALL "rm_fluidchannel_standard_step_profile" USING
               BY REFERENCE FC-SECTION BY REFERENCE FC-REACH
               BY VALUE LIT-1-5 BY REFERENCE STATIONS
               BY VALUE STATIONS-LEN
               BY VALUE DEPTHS-LEN
               BY REFERENCE PROFILE-OUT BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "standard_step_profile" TO MSG-LABEL
           IF STATUS-V NOT = 0 PERFORM FAIL-PARA END-IF
           CALL "rm_fluidchannel_standard_step_depth" USING
               BY REFERENCE FC-SECTION BY REFERENCE FC-REACH
               BY VALUE LIT-1-5 BY VALUE LIT-10-0
               BY REFERENCE Q BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "standard_step_profile first station" TO MSG-LABEL
           COMPUTE DIFF = FUNCTION ABS(Q - PROFILE-DEPTH(1))
           IF STATUS-V NOT = 0 OR DIFF > 1.0E-9
               PERFORM FAIL-PARA
           END-IF.

      *> Input that the C library rejects gives a status, not a stop.
       CHECK-ERRORS.
           INITIALIZE FC-SECTION FC-ERROR-DETAIL
           MOVE 3.0 TO FC-SECTION-WIDTH
           CALL "rm_fluidchannel_flow_area" USING
               BY REFERENCE FC-SECTION BY VALUE NEG-ONE
               BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "negative depth gives a status" TO MSG-LABEL
           IF STATUS-V = 0 PERFORM FAIL-PARA END-IF
           CALL "rm_fluidchannel_error_kind" USING
               BY VALUE STATUS-V RETURNING KIND-V
           IF KIND-V NOT = RM-FC-INVALID-INPUT
               AND KIND-V NOT = RM-FC-OUT-OF-RANGE
               PERFORM FAIL-PARA
           END-IF
      *>   A null section pointer gives the status null_pointer.
           CALL "rm_fluidchannel_flow_area" USING
               BY VALUE NULL-DETAIL BY VALUE LIT-1-0
               BY REFERENCE Y BY VALUE NULL-DETAIL
               RETURNING STATUS-V
           MOVE "null section gives null_pointer" TO MSG-LABEL
           CALL "rm_fluidchannel_error_kind" USING
               BY VALUE STATUS-V RETURNING KIND-V
           IF KIND-V NOT = RM-FC-NULL-POINTER PERFORM FAIL-PARA END-IF
      *>   An unknown section kind gives a status.
           MOVE 9 TO FC-SECTION-KIND
           CALL "rm_fluidchannel_flow_area" USING
               BY REFERENCE FC-SECTION BY VALUE LIT-1-0
               BY REFERENCE Y BY REFERENCE FC-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "unknown section kind gives a status" TO MSG-LABEL
           IF STATUS-V = 0 PERFORM FAIL-PARA END-IF.

      *> The float versions, and the functions that return text.
       CHECK-F32-AND-TEXT.
           MOVE "flow_area_f32" TO MSG-LABEL
           MOVE 3.0 TO F32-WIDTH
           INITIALIZE FC-SECTION-F32
           MOVE F32-WIDTH TO FC-SECTION32-WIDTH
           MOVE 1.0 TO FC-F32-VALUE-1
           CALL "rm_fluidchannel_flow_area_f32" USING
               BY REFERENCE FC-SECTION-F32 BY VALUE FC-F32-BY-VALUE-1
               BY REFERENCE F32-OUT BY VALUE NULL-DETAIL
               RETURNING STATUS-V
           IF STATUS-V NOT = 0 OR F32-OUT NOT = 3.0
               PERFORM FAIL-PARA
           END-IF
           MOVE "version text" TO MSG-LABEL
           CALL "rm_fluidchannel_version" RETURNING NAME-PTR
           IF NAME-PTR = NULL PERFORM FAIL-PARA
           ELSE
               SET ADDRESS OF NAME-TXT TO NAME-PTR
               IF NAME-TXT(1:1) < "0" OR NAME-TXT(1:1) > "9"
                   PERFORM FAIL-PARA
               END-IF
           END-IF
           MOVE "kind name text" TO MSG-LABEL
           CALL "rm_fluidchannel_error_kind_name" USING
               BY VALUE RM-FC-INVALID-INPUT RETURNING NAME-PTR
           SET ADDRESS OF NAME-TXT TO NAME-PTR
           IF NAME-TXT(1:13) NOT = "invalid_input"
               PERFORM FAIL-PARA
           END-IF.
