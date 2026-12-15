with Ricemath_Fluid_Channel.Step;
separate (Crate_Tests)
package body Gvf_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   package Checks is
      package S is new Ricemath_Fluid_Channel.Step (Real);
      package V renames S.Gvf;
      package F is new Fixture_Support (Real);
      procedure Run;
   end Checks;
   package body Checks is
      use V.Shapes;
      procedure Replay is
         Which : Positive := 1;
         Names : constant array (1 .. 4) of Text := [To_Text ("friction_slope"),
           To_Text ("gvf_slope"), To_Text ("direct_step_length"), To_Text ("standard_step_depth")];
         Counts : constant array (1 .. 4) of Natural := [88, 157, 123, 121];
         Data : constant F.Table := F.Read ("tests/fixtures/values" & Suffix & ".tsv");
         function Evaluate (Variant : String; A : F.Arguments) return F.Result is
            At_Sign : constant Natural := Ada.Strings.Fixed.Index (Variant, "@");
            Last : constant Positive := (if At_Sign = 0 then Variant'Last else At_Sign - 1);
            Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
            Second : constant Natural := Ada.Strings.Fixed.Index (Variant, "/", Slash + 1);
            D : constant Real := Real (F.Number
              (Variant (Slash + 1 .. (if Second = 0 then Last else Second - 1))));
            Kind : constant String := Variant (Variant'First .. Slash - 1);
            Shape : constant V.Shapes.Section :=
              (if Kind = "rect" then (Rectangular, D) elsif Kind = "tri" then (Triangular, D)
               elsif Kind = "circ" then (Circular, D) else
                 (Trapezoidal, D, Real (F.Number (Variant (Second + 1 .. Last)))));
            Steps : constant V.Step_Count := (if At_Sign = 0 then 1 else
              V.Step_Count'Value (Variant (At_Sign + 1 .. Variant'Last)));
            R : constant V.Result := (case Which is
              when 1 => V.Friction_Slope (Shape, A (1), A (2), A (3), A (4)),
              when 2 => V.Gvf_Slope (Shape, A (1), A (2), A (3), A (4), A (5), A (6)),
              when 3 => V.Direct_Step_Length
                (Shape, A (1), A (2), A (3), A (4), A (5), A (6), A (7), Steps),
              when others => S.Standard_Step_Depth
                (Shape, A (1), A (2), A (3), A (4), A (5), A (6), A (7)));
         begin
            return (if R.Success then (True, R.Value) else (False, R.Fault));
         end Evaluate;
      begin
         --  Given every core fixture, when both types replay, then O/X/P and errors agree.
         for I in Names'Range loop
            Which := I;
            Assert (F.Replay (Data, Image (Names (I)), Evaluate'Access) = Counts (I), "row count");
         end loop;
      end Replay;
      procedure Properties is
         Shapes : constant array (1 .. 4) of V.Shapes.Section :=
           [(Rectangular, 3.0), (Trapezoidal, 2.0, 1.5), (Triangular, 0.75), (Circular, 3.0)];
         procedure Near (A, B, Tolerance : Real) is
         begin
            Assert (abs (A - B) <= Tolerance * abs B, "GVF property");
         end Near;
         N : constant Real := Real (Long_Float'(0.013));
         G : constant Real := Real (Long_Float'(9.80665));
         Forward, Reverse_Length, Previous, Sf, Coarse, Fine, Y, Half, E0, E1, F1 : Real;
         R : V.Result;
      begin
         --  Given all shapes, when depths reverse, then the signed length reverses.
         for Shape of Shapes loop
            Forward := V.Direct_Step_Length (Shape, 1.0, N, 0.001, 1.0, G, 1.0, 2.0, 32).Value;
            Reverse_Length := V.Direct_Step_Length
              (Shape, 1.0, N, 0.001, 1.0, G, 2.0, 1.0, 32).Value;
            Near (-Reverse_Length, Forward, 256.0 * V.Math.Epsilon);
         end loop;
         for Shape of Shapes (1 .. 2) loop
            Previous := Real'Last;
            --  Given increasing depth, when friction is evaluated, then it falls.
            for Depth of F.Arguments'[0.1, 0.5, 1.0, 2.0] loop
               Sf := V.Friction_Slope (Shape, Depth, 1.0, N, 1.0).Value;
               Assert (Sf < Previous, "falling friction"); Previous := Sf;
            end loop;
            Sf := V.Friction_Slope (Shape, 1.0, 1.0, N, 1.0).Value;
            Assert (V.Gvf_Slope (Shape, 1.0, 1.0, N, Sf, 1.0, G).Value = 0.0, "level");
            Coarse := V.Direct_Step_Length (Shape, 1.0, N, Sf, 1.0, G, 1.05, 2.0, 64).Value;
            Fine := V.Direct_Step_Length (Shape, 1.0, N, Sf, 1.0, G, 1.05, 2.0, 128).Value;
            Near (Coarse, Fine, 0.001);
            R := V.Direct_Step_Length (Shape, 1.0, N, Sf, 1.0, G, 1.0, 1.0, 1);
            Assert (not R.Success and then R.Fault.Kind = No_Value, "zero denominator");
            Assert (V.Direct_Step_Length
              (Shape, 1.0, N, 0.001, 1.0, G, 1.0, 1.0, 8).Value = 0.0, "equal depths");
            --  Given either flow branch, when stepped, then energy and branch are preserved.
            for Depth of F.Arguments'[1.0, 0.1] loop
               declare
                  Dx : constant Real := (if Depth = 1.0 then 10.0 else -1.0);
               begin
                  Y := S.Standard_Step_Depth (Shape, 1.0, N, 0.001, 1.0, G, Depth, Dx).Value;
                  E0 := V.Energy (Shape, Depth, 1.0, G).Value;
                  E1 := V.Energy (Shape, Y, 1.0, G).Value;
                  Sf := V.Friction_Slope (Shape, Depth, 1.0, N, 1.0).Value;
                  F1 := V.Friction_Slope (Shape, Y, 1.0, N, 1.0).Value;
                  Near (E1 - Dx * F1 * 0.5, E0 + Dx * Sf * 0.5 - 0.001 * Dx,
                        256.0 * V.Math.Epsilon);
                  Assert ((Y > V.Flow.Critical_Flow.Critical_Depth (Shape, 1.0, G).Value)
                          = (Dx > 0.0), "same branch");
                  Half := S.Standard_Step_Depth
                    (Shape, 1.0, N, 0.001, 1.0, G, Depth, Dx * 0.5).Value;
                  Near (S.Standard_Step_Depth
                    (Shape, 1.0, N, 0.001, 1.0, G, Half, Dx * 0.5).Value, Y, 1.0e-4);
                  Near (S.Standard_Step_Depth
                    (Shape, 1.0, N, 0.001, 1.0, G, Depth, Dx * 1.0e-6).Value, Depth, 1.0e-6);
               end;
            end loop;
         end loop;
      end Properties;
      --  Given conflicting invalid inputs, when called, then Rust checks and texts win.
      procedure Errors is
         Shape : constant V.Shapes.Section := (Rectangular, 3.0);
         procedure Bad (R : V.Result; Want : String) is
         begin
            Assert (not R.Success and then Message (R.Fault) = Want, "Rust error text");
         end Bad;
      begin
         Bad (V.Friction_Slope ((Rectangular, 0.0), 0.0, -1.0, 0.0, 0.0),
              "invalid input width: must be greater than 0");
         Bad (V.Gvf_Slope (Shape, 1.0, -1.0, 0.0, 0.0, 0.0, 0.0),
              "invalid input discharge: must be at least 0");
         Bad (V.Direct_Step_Length (Shape, 1.0, 0.01, 0.001, 1.0, 9.81, 1.0, 2.0, 0),
              "invalid input steps: must be at least 1");
         Bad (S.Standard_Step_Depth (Shape, 1.0, 0.01, 0.001, 1.0, 9.81, 1.0, 0.0),
              "invalid input dx: must not be zero");
         Bad (V.Gvf_Slope ((Rectangular, 1.0), 1.0, 1.0, 0.01, 0.001, 1.0, 1.0),
              "no value: the profile slope is singular at critical flow");
      end Errors;
      procedure Run is
      begin
         Replay; Properties; Errors;
      end Run;
   end Checks;
   package F32 is new Checks (Float, "_f32");
   package F64 is new Checks (Long_Float, "");
   --  Given identical Float inputs, when both precisions run, then Rust bounds hold.
   procedure Compare is
      use F32.V.Shapes;
      Small : constant array (1 .. 4) of F32.V.Shapes.Section :=
        [(Rectangular, 3.0), (Trapezoidal, 2.0, 1.5), (Triangular, 0.75), (Circular, 3.0)];
      Large : constant array (1 .. 4) of F64.V.Shapes.Section :=
        [(F64.V.Shapes.Rectangular, 3.0), (F64.V.Shapes.Trapezoidal, 2.0, 1.5),
         (F64.V.Shapes.Triangular, 0.75), (F64.V.Shapes.Circular, 3.0)];
      N : constant Float := 0.013;
      G : constant Float := 9.80665;
      Slope : constant Float := 0.01;
   begin
      for I in Small'Range loop
         for Y of F32.F.Arguments'[0.5, 1.0, 2.0] loop
            declare
               Dx : constant Float := (if Y > F32.V.Flow.Critical_Flow.Critical_Depth
                 (Small (I), 1.0, G).Value then 1.0 else -1.0);
               A : constant F32.F.Arguments :=
                 [F32.V.Friction_Slope (Small (I), Y, 1.0, N, 1.0).Value,
                  F32.V.Gvf_Slope (Small (I), Y, 1.0, N, Slope, 1.0, G).Value,
                  F32.V.Direct_Step_Length (Small (I), 1.0, N, Slope, 1.0, G, 1.0, 2.0, 32).Value,
                  F32.S.Standard_Step_Depth (Small (I), 1.0, N, Slope, 1.0, G, Y, Dx).Value];
               B : constant F64.F.Arguments :=
                 [F64.V.Friction_Slope (Large (I), Long_Float (Y), 1.0, Long_Float (N), 1.0).Value,
                  F64.V.Gvf_Slope (Large (I), Long_Float (Y), 1.0,
                    Long_Float (N), Long_Float (Slope), 1.0, Long_Float (G)).Value,
                  F64.V.Direct_Step_Length (Large (I), 1.0, Long_Float (N),
                    Long_Float (Slope), 1.0, Long_Float (G), 1.0, 2.0, 32).Value,
                  F64.S.Standard_Step_Depth (Large (I), 1.0, Long_Float (N),
                    Long_Float (Slope), 1.0, Long_Float (G), Long_Float (Y), Long_Float (Dx)).Value];
            begin
               for J in A'Range loop
                  Assert (abs (Long_Float (A (J)) - B (J)) <=
                    (if J = 4 then 64.0 else 256.0) * Long_Float (Float'Model_Epsilon)
                    * abs B (J), "Rust precision bound at identical inputs");
               end loop;
            end;
         end loop;
      end loop;
   end Compare;
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Run; F64.Run; Compare;
   end Properties;
end Gvf_Tests;
