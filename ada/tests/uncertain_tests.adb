with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Crate_Tests;
with Ricemath_Fluid_Channel.Measured_Forms;
with Ricemath_Fluid_Channel.Section_Uncertain;
package body Uncertain_Tests is
   use AUnit.Assertions;
   use Ricemath_Fluid_Channel;
   package U is new Ricemath_Fluid_Channel.Section_Uncertain (Long_Float);
   use type U.Plain.Shapes.Section_Kind;
   package F is new Crate_Tests.Fixture_Support (Long_Float);
   package M is new Ricemath_Fluid_Channel.Measured_Forms (Long_Float);

   function Mv (V : Long_Float; Sd : Long_Float := 0.0) return M.Measured is (V, Sd);

   function Near (A, B : Long_Float) return Boolean is
     (abs (A - B) <= 1.0e-12 * (1.0 + abs B));

   --  Given tests/data/uncertain_reference.tsv, when exact measured inputs run, then the
   --  value and gradient agree with the reference, the deviation is 0 and the nominal
   --  bits equal the plain call.
   procedure Test_Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Cut : array (0 .. 9) of Natural := [others => 0];
            Tabs : Natural := 0;
         begin
            Cut (0) := Line'First - 1;
            for I in Line'Range loop
               if Line (I) = ASCII.HT and then Tabs < 9 then
                  Tabs := Tabs + 1;
                  Cut (Tabs) := I;
               end if;
            end loop;
            --  Only the nine-column section rows; the jump rows have more columns.
            if Tabs = 8 and then Line (Line'First) /= '#' then
               Cut (9) := Line'Last + 1;
               declare
                  function Col (K : Positive) return String is
                    (Line (Cut (K - 1) + 1 .. Cut (K) - 1));
                  Name : constant String := Col (1);
                  Kind : constant String := Col (2);
                  P1 : constant Long_Float := F.Number (Col (3));
                  P2 : constant Long_Float := F.Number (Col (4));
                  Y : constant Long_Float := F.Number (Col (5));
                  M : constant U.Measured_Section :=
                    (if Kind = "rect" then (U.Plain.Shapes.Rectangular, (P1, 0.0))
                     elsif Kind = "trap" then (U.Plain.Shapes.Trapezoidal, (P1, 0.0), (P2, 0.0))
                     else (U.Plain.Shapes.Triangular, (P1, 0.0)));
               begin
                  if Kind /= "circ" and then Name in "flow_area" | "wetted_perimeter" | "top_width" | "hydraulic_radius"
                    | "centroid_depth"
                  then
                     declare
                        R : constant U.Result :=
                          (if Name = "flow_area" then U.Flow_Area (M, (Y, 0.0))
                           elsif Name = "wetted_perimeter" then U.Wetted_Perimeter (M, (Y, 0.0))
                           elsif Name = "hydraulic_radius" then U.Hydraulic_Radius (M, (Y, 0.0))
                           elsif Name = "centroid_depth" then U.Centroid_Depth (M, (Y, 0.0))
                           else U.Top_Width (M, (Y, 0.0)));
                     begin
                        Count := Count + 1;
                        Assert (R.Success and then R.Std_Dev = 0.0, Name & ": exact gives zero");
                        Assert (Near (R.Value, F.Number (Col (9))), Name & ": value");
                        Assert (Near (R.Gradient (R.Count), F.Number (Col (8))),
                                Name & ": depth gradient");
                        Assert (Near (R.Gradient (1), F.Number (Col (6))),
                                Name & ": first gradient");
                        --  Given measured inputs with a deviation, then the deviation uses
                        --  the full reference gradient (identity correlation).
                        declare
                           S : constant Long_Float := 0.01;
                           SD : constant Long_Float := 0.02;
                           M2 : constant U.Measured_Section :=
                             (if Kind = "rect" then (U.Plain.Shapes.Rectangular, (P1, S))
                              elsif Kind = "trap"
                              then (U.Plain.Shapes.Trapezoidal, (P1, S), (P2, S))
                              else (U.Plain.Shapes.Triangular, (P1, S)));
                           N : constant Long_Float := F.Number (Col (6));
                           G2 : constant Long_Float := F.Number (Col (7));
                           GD : constant Long_Float := F.Number (Col (8));
                           Var : constant Long_Float :=
                             (N * S) ** 2 + (GD * SD) ** 2
                             + (if Kind = "trap" then (G2 * S) ** 2 else 0.0);
                           RU : constant U.Result :=
                             (if Name = "flow_area" then U.Flow_Area (M2, (Y, SD))
                              elsif Name = "wetted_perimeter" then U.Wetted_Perimeter (M2, (Y, SD))
                              elsif Name = "hydraulic_radius" then U.Hydraulic_Radius (M2, (Y, SD))
                              elsif Name = "centroid_depth" then U.Centroid_Depth (M2, (Y, SD))
                              else U.Top_Width (M2, (Y, SD)));
                        begin
                           Assert (RU.Success and then Near (RU.Value, R.Value),
                                   Name & ": uncertain nominal equals exact nominal");
                           if Name in "hydraulic_radius" | "centroid_depth" then
                              Assert (Near (RU.Std_Dev, Ada.Numerics.Long_Elementary_Functions.Sqrt (Var)),
                                      Name & ": deviation from full gradient");
                           end if;
                        end;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count > 0, "rows replayed");
   end Test_Reference;

   --  Given a std_dev that is negative, infinite or NaN, when called, then the error names
   --  std_dev; an invalid nominal keeps the plain reason.
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf : constant Long_Float := F.Floats.Infinity;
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
      Assert (I.Success and then Near (I.Std_Dev, 0.223606797749979), "identity");
      Assert (C.Success and then Near (C.Std_Dev, 0.1 * 1.0 + 0.1 * 2.0), "full correlation");
   end Test_Near_Limit;

   --  Given the new Hydraulic_Radius and Centroid_Depth forms, when the inputs are fully
   --  correlated, near the depth limit, or circular, then the deviation uses the matrix,
   --  the note holds near_limit, and a circle is unavailable. Plain bits are unchanged.
   --  The reference file has no correlated, seam or near-limit rows for these two
   --  functions, so those cases use the reference rect row (3.0, 0.5): gradient (0.03125,
   --  0.5625) for the radius and (0.0, 0.5) for the centroid depth. No seam case exists
   --  in the Ada form: the circle seams are not written, so only the circle is checked.
   procedure Test_New_Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      M : constant U.Measured_Section := (U.Plain.Shapes.Rectangular, (3.0, 0.1));
      Full : constant U.Correlation := [[1.0, 1.0], [1.0, 1.0]];
      Plain_R : constant U.Plain.Result :=
        U.Plain.Hydraulic_Radius ((U.Plain.Shapes.Rectangular, 3.0), 0.5);
      Plain_C : constant U.Plain.Result :=
        U.Plain.Centroid_Depth ((U.Plain.Shapes.Rectangular, 3.0), 0.5);
      R : constant U.Result := U.Hydraulic_Radius (M, (0.5, 0.02), Full);
      C : constant U.Result := U.Centroid_Depth (M, (0.5, 0.02), Full);
      RN : constant U.Result := U.Hydraulic_Radius (M, (0.1, 0.06));
      CN : constant U.Result := U.Centroid_Depth (M, (0.1, 0.06));
      Circ : constant U.Measured_Section := (U.Plain.Shapes.Circular, (2.0, 0.0));
      RC : constant U.Result := U.Hydraulic_Radius (Circ, (0.5, 0.0));
      CC : constant U.Result := U.Centroid_Depth (Circ, (0.5, 0.0));
   begin
      Assert (R.Success and then R.Value = Plain_R.Value, "radius: same bits as plain");
      Assert (C.Success and then C.Value = Plain_C.Value, "centroid: same bits as plain");
      Assert (Near (R.Std_Dev, 0.03125 * 0.1 + 0.5625 * 0.02), "radius: full correlation");
      Assert (Near (C.Std_Dev, 0.5 * 0.02), "centroid: full correlation");
      Assert (RN.Success and then U.Unc.Image (RN.Note) = "near_limit: depth",
              "radius: near_limit");
      Assert (CN.Success and then U.Unc.Image (CN.Note) = "near_limit: depth",
              "centroid: near_limit");
      Assert (not RC.Success and then not CC.Success, "circle: unavailable");
   end Test_New_Forms;

   --  Given the measured forms of the weir, parabola, compound and sediment functions,
   --  when they run, then the value equals the plain call, the gradient is the analytic one,
   --  and a negative deviation or a bad correlation is an error.
   procedure Test_Measured_Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Plain : constant M.Weir_Plain.Result := M.Weir_Plain.Rectangular_Weir_Discharge
        (2.0, 0.5, 0.6, 9.81);
      R : constant M.Result := M.Rectangular_Weir_Discharge
        (Mv (2.0, 0.01), Mv (0.5, 0.005), Mv (0.6), Mv (9.81));
      Q : constant Long_Float := Plain.Value;
      Shields : constant M.Result := M.Shields_Parameter
        (Mv (5.0, 0.1), Mv (2650.0), Mv (1000.0), Mv (0.002), Mv (9.81));
      Plain_Shields : constant M.Expansion_Plain.Result :=
        M.Expansion_Plain.Shields_Parameter (5.0, 2650.0, 1000.0, 0.002, 9.81);
      Flow : constant M.Result := M.Compound_Flow_Area
        ((Mv (4.0), Mv (0.0), Mv (1.0), Mv (10.0), Mv (6.0)), Mv (2.1, 0.01));
      Plain_Flow : constant M.Expansion_Plain.Result := M.Expansion_Plain.Compound_Flow_Area
        ((4.0, 0.0, 1.0, 10.0, 6.0), 2.1);
   begin
      Assert (R.Success and then Plain.Success and then R.Value = Q, "weir value is plain");
      Assert (Near (R.Gradient (1), Q / 2.0) and then Near (R.Gradient (2), 1.5 * Q / 0.5)
              and then Near (R.Gradient (3), Q / 0.6), "weir gradient");
      Assert (abs (R.Gradient (4) - 0.5 * Q / 9.81) <= 1.0e-8 * Q, "weir gradient of g");
      Assert (R.Count = 4 and then R.Std_Dev > 0.0, "weir count and deviation");
      Assert (Shields.Success and then Plain_Shields.Success
              and then Shields.Value = Plain_Shields.Value, "shields value is plain");
      Assert (abs (Shields.Gradient (1) - Shields.Value / 5.0) <= 1.0e-9 * Shields.Value,
              "shields gradient");
      Assert (Flow.Success and then Plain_Flow.Success and then Flow.Value = Plain_Flow.Value
              and then Flow.Count = 6 and then Flow.Std_Dev > 0.0, "compound value is plain");
      Assert (not M.Rectangular_Weir_Discharge
                (Mv (2.0, -1.0), Mv (0.5), Mv (0.6), Mv (9.81)).Success, "negative deviation");
      Assert (not M.Rectangular_Weir_Discharge
                (Mv (-2.0), Mv (0.5), Mv (0.6), Mv (9.81)).Success, "invalid plain input");
      Assert (not M.Parabola_Area (Mv (0.0), Mv (1.0)).Success, "parabola invalid input");
      Assert (not M.Rectangular_Weir_Discharge
                (Mv (2.0), Mv (0.5), Mv (0.6), Mv (9.81), Corr => M.Unc.Identity (3)).Success,
              "wrong correlation size");
      Assert (M.Rectangular_Weir_Discharge
                (Mv (2.0, 0.01), Mv (0.5, 0.005), Mv (0.6), Mv (9.81),
                 Corr => M.Unc.Identity (4)).Std_Dev = R.Std_Dev, "identity correlation");
   end Test_Measured_Forms;

   --  Given the measured forms of the section and culvert functions, when they run, then the
   --  value equals the plain call, the gradient is the analytic one for a power law, and an
   --  invalid input or a bad deviation is an error.
   procedure Test_Section_Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Plain : constant M.Uniform_Plain.Result := M.Uniform_Plain.Manning_Discharge
        ((M.Uniform_Plain.Shapes.Rectangular, 3.0), 1.2, 0.013, 0.001, 1.0);
      R : constant M.Result := M.Manning_Discharge
        ((M.Rectangular, Mv (3.0, 0.02)), Mv (1.2, 0.01), Mv (0.013, 0.001), Mv (0.001), Mv (1.0));
      Energy : constant M.Result := M.Specific_Energy
        ((M.Trapezoidal, Mv (2.0), Mv (1.5)), Mv (0.8), Mv (3.0, 0.1), Mv (9.81));
      Plain_Energy : constant M.Energy_Plain.Result := M.Energy_Plain.Specific_Energy
        ((M.Energy_Plain.Shapes.Trapezoidal, 2.0, 1.5), 0.8, 3.0, 9.81);
      Loss : constant M.Result := M.Culvert_Full_Flow_Loss
        ((Kind => M.Box_Barrel, Length => Mv (30.0), N => Mv (0.013), Entrance_Loss => Mv (0.5),
          Span => Mv (2.0), Rise => Mv (1.5)), Mv (4.0, 0.1), Mv (1.0), Mv (9.81));
      Plain_Loss : constant M.Culvert_Plain.Result := M.Culvert_Plain.Culvert_Full_Flow_Loss
        ((Shape => (M.Culvert_Plain.Shapes.Box_Barrel, 2.0, 1.5), Length => 30.0, N => 0.013,
          Entrance_Loss => 0.5), 4.0, 1.0, 9.81);
   begin
      Assert (R.Success and then Plain.Success and then R.Value = Plain.Value, "manning is plain");
      Assert (R.Count = 5 and then abs (R.Gradient (4) - 0.5 * R.Value / 0.001) <= 1.0e-6 * R.Value
              and then abs (R.Gradient (3) + R.Value / 0.013) <= 1.0e-6 * R.Value
              and then R.Std_Dev > 0.0, "manning gradient");
      Assert (Energy.Success and then Plain_Energy.Success and then Energy.Value = Plain_Energy.Value
              and then Energy.Count = 5, "energy is plain");
      Assert (Loss.Success and then Plain_Loss.Success and then Loss.Value = Plain_Loss.Value
              and then Loss.Count = 8, "culvert loss is plain");
      Assert (not M.Manning_Discharge
                ((M.Rectangular, Mv (-3.0)), Mv (1.2), Mv (0.013), Mv (0.001), Mv (1.0)).Success,
              "invalid section");
      Assert (not M.Froude_Number
                ((M.Circular, Mv (1.0)), Mv (0.5, -1.0), Mv (1.0), Mv (9.81)).Success,
              "negative deviation");
      Assert (not M.Culvert_Full_Flow_Discharge
                ((Kind => M.Circular_Barrel, Length => Mv (30.0), N => Mv (0.013),
                  Entrance_Loss => Mv (0.5), Barrel_Diameter => Mv (1.0)),
                 Mv (-1.0), Mv (1.0), Mv (9.81)).Success, "invalid loss");
   end Test_Section_Forms;

   overriding function Name (T : Uncertain_Test_Case) return AUnit.Message_String is
     (AUnit.Format ("uncertain"));

   overriding procedure Register_Tests (T : in out Uncertain_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Reference'Access, "uncertain reference");
      Register_Routine (T, Test_Invalid'Access, "uncertain invalid inputs");
      Register_Routine (T, Test_Near_Limit'Access, "uncertain near limit and correlation");
      Register_Routine (T, Test_New_Forms'Access, "uncertain new forms correlated near limit");
      Register_Routine (T, Test_Measured_Forms'Access, "uncertain measured forms");
      Register_Routine (T, Test_Section_Forms'Access, "uncertain section and culvert forms");
   end Register_Tests;
end Uncertain_Tests;
