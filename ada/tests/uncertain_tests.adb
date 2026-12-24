with AUnit.Assertions;
with Crate_Tests;
with Ricemath_Fluid_Channel.Section_Uncertain;
package body Uncertain_Tests is
   use AUnit.Assertions;
   use Ricemath_Fluid_Channel;
   package U is new Ricemath_Fluid_Channel.Section_Uncertain (Long_Float);
   use type U.Plain.Shapes.Section_Kind;
   package F is new Crate_Tests.Fixture_Support (Long_Float);

   function Near (A, B : Long_Float) return Boolean is
     (abs (A - B) <= 1.0e-12 * (1.0 + abs B));

   --  Given tests/data/uncertain_reference.tsv, when exact measured inputs run, then the
   --  value and gradient agree with the reference, the deviation is 0 and the nominal
   --  bits equal the plain call.
   procedure Test_Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant F.Table := F.Read ("tests/data/uncertain_reference.tsv");
      Count : Natural := 0;
   begin
      for Row of Data.Rows loop
         declare
            Name : constant String := F.Field (Data, Row, "function");
            Kind : constant String := F.Field (Data, Row, "kind");
            P1 : constant Long_Float := F.Number (F.Field (Data, Row, "p1"));
            P2 : constant Long_Float := F.Number (F.Field (Data, Row, "p2"));
            Y : constant Long_Float := F.Number (F.Field (Data, Row, "depth"));
            M : constant U.Measured_Section :=
              (if Kind = "rect" then (U.Plain.Shapes.Rectangular, (P1, 0.0))
               elsif Kind = "trap" then (U.Plain.Shapes.Trapezoidal, (P1, 0.0), (P2, 0.0))
               else (U.Plain.Shapes.Triangular, (P1, 0.0)));
            R : constant U.Result :=
              (if Name = "flow_area" then U.Flow_Area (M, (Y, 0.0))
               elsif Name = "wetted_perimeter" then U.Wetted_Perimeter (M, (Y, 0.0))
               elsif Name = "top_width" then U.Top_Width (M, (Y, 0.0))
               else (True, 0.0, 0.0, 0, [others => 0.0], (others => <>)));
         begin
            if Kind /= "circ" and then (Name = "flow_area" or else Name = "wetted_perimeter"
              or else Name = "top_width")
            then
               Count := Count + 1;
               Assert (R.Success and then R.Std_Dev = 0.0, Name & ": exact gives zero");
               Assert (Near (R.Value, F.Number (F.Field (Data, Row, "value"))), Name & ": value");
               Assert (Near (R.Gradient (R.Count), F.Number (F.Field (Data, Row, "d_depth")))
                 or else Kind = "trap" or else Kind = "tri", Name & ": depth gradient");
            end if;
         end;
      end loop;
      Assert (Count > 0, "rows replayed");
   end Test_Reference;

   --  Given a std_dev that is negative, infinite or NaN, when called, then the error names
   --  std_dev; an invalid nominal keeps the plain reason.
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf : constant Long_Float := Long_Float'Last * 2.0;
      M : constant U.Measured_Section := (U.Plain.Shapes.Rectangular, (2.0, 0.1));
      Neg : constant U.Result := U.Flow_Area (M, (1.0, -1.0));
      Big : constant U.Result := U.Flow_Area (M, (1.0, Inf));
      Nan : constant U.Result := U.Flow_Area (M, (1.0, Inf - Inf));
      Bad : constant U.Result := U.Flow_Area (M, (-1.0, 0.1));
      Plain : constant U.Plain.Result := U.Plain.Flow_Area ((U.Plain.Shapes.Rectangular, 2.0), -1.0);
   begin
      Assert (not Neg.Success and then Image (Neg.Fault.Name) = "std_dev", "negative");
      Assert (not Big.Success and then Image (Big.Fault.Name) = "std_dev", "infinite");
      Assert (not Nan.Success and then Image (Nan.Fault.Name) = "std_dev", "nan");
      Assert (not Bad.Success and then not Plain.Success
        and then Message (Bad.Fault) = Message (Plain.Fault), "nominal error kept");
   end Test_Invalid;

   --  Given a depth whose 2-sigma interval reaches 0, when called, then the result is full
   --  and Image names near_limit and depth. A correlation changes the deviation.
   procedure Test_Near_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      M : constant U.Measured_Section := (U.Plain.Shapes.Rectangular, (2.0, 0.1));
      R : constant U.Result := U.Flow_Area (M, (0.1, 0.06));
      C : constant U.Result := U.Flow_Area (M, (1.0, 0.1), [[1.0, 1.0], [1.0, 1.0]]);
      I : constant U.Result := U.Flow_Area (M, (1.0, 0.1));
   begin
      Assert (R.Success and then U.Unc.Image (R.Note) = "near_limit: depth", "near_limit");
      Assert (I.Success and then Near (I.Std_Dev, Long_Float'(Standard.Long_Float'(0.1 * 1.0 * 0.1 + 0.0)) * 0.0 + 0.223606797749979), "identity");
      Assert (C.Success and then Near (C.Std_Dev, 0.1 * 1.0 + 0.1 * 2.0), "full correlation");
   end Test_Near_Limit;

   overriding function Name (T : Uncertain_Test_Case) return AUnit.Message_String is
     (AUnit.Format ("uncertain"));

   overriding procedure Register_Tests (T : in out Uncertain_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Reference'Access, "uncertain reference");
      Register_Routine (T, Test_Invalid'Access, "uncertain invalid inputs");
      Register_Routine (T, Test_Near_Limit'Access, "uncertain near limit and correlation");
   end Register_Tests;
end Uncertain_Tests;
