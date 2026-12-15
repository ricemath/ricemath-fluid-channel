with Ricemath_Fluid_Channel.Energy;
separate (Crate_Tests)
package body Energy_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   package Checks is
      package E is new Ricemath_Fluid_Channel.Energy (Real);
      package F is new Fixture_Support (Real);
      procedure Replay;
      procedure Properties;
      procedure Edges;
   end Checks;
   package body Checks is
      use E.Shapes;
      procedure Replay is
      Which : Positive := 1;
      Names : constant array (1 .. 5) of Text :=
        [To_Text ("specific_energy"), To_Text ("alternate_depth"),
         To_Text ("minimum_specific_energy"), To_Text ("energy_discharge"),
         To_Text ("max_discharge_at_energy")];
      function Evaluate (Variant : String; Args : F.Arguments) return F.Result is
         Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
         Second : constant Natural := Ada.Strings.Fixed.Index (Variant, "/", Slash + 1);
         D : constant Real := Real (F.Number
           (Variant (Slash + 1 .. (if Second = 0 then Variant'Last else Second - 1))));
         Kind : constant String := Variant (Variant'First .. Slash - 1);
         S : constant E.Shapes.Section :=
           (if Kind = "rect" then (Rectangular, D) elsif Kind = "tri" then (Triangular, D)
            elsif Kind = "circ" then (Circular, D) else
              (Trapezoidal, D, Real (F.Number (Variant (Second + 1 .. Variant'Last)))));
         R : constant E.Result :=
           (case Which is
              when 1 => E.Specific_Energy (S, Args (1), Args (2), Args (3)),
              when 2 => E.Alternate_Depth (S, Args (1), Args (2), Args (3)),
              when 3 => E.Minimum_Specific_Energy (S, Args (1), Args (2)),
              when 4 => E.Energy_Discharge (S, Args (1), Args (2), Args (3)),
              when others => E.Max_Discharge_At_Energy (S, Args (1), Args (2)));
      begin
         return (if R.Success then (True, R.Value) else (False, R.Fault));
      end Evaluate;
      begin
      --  Given all energy fixtures, when replayed, then O/X/P and named errors agree.
      for I in Names'Range loop
         Which := I;
         declare
            Path : constant String :=
              (if I <= 2 then "tests/fixtures/values" else "tests/data/energy_curve");
            Data : constant F.Table := F.Read (Path & Suffix & ".tsv");
         begin
            Assert (F.Replay (Data, Image (Names (I)), Evaluate'Access) > 0, "energy rows");
         end;
      end loop;
      end Replay;
      procedure Properties is
      procedure Near (A, B : Real; Factor : Real := 256.0) is
      begin
         Assert (abs (A - B) <= Factor * E.Math.Epsilon * abs B, "energy balance");
      end Near;
      Sections : constant array (1 .. 4) of E.Shapes.Section :=
        [(Rectangular, 3.0), (Trapezoidal, 2.0, 1.5), (Triangular, 0.75), (Circular, 1.2)];
      G : constant Real := Real (Long_Float'(9.80665));
   begin
      --  Given all shapes, when inverted, then critical minima and energy balance hold.
      for S of Sections loop
         for Q of F.Arguments'[0.1, 2.0] loop
            declare
               Yc : constant Real := E.Flow.Critical_Flow.Critical_Depth (S, Q, G).Value;
               Ec : constant Real := E.Specific_Energy (S, Yc, Q, G).Value;
               Upper : constant Real := (if S.Kind = Circular then
                 Real'Min (2.0 * Yc, 0.95 * S.Diameter) else 2.0 * Yc);
            begin
               Assert (Ec < E.Specific_Energy (S, 0.99 * Yc, Q, G).Value and then
                       Ec < E.Specific_Energy (S, 1.01 * Yc, Q, G).Value, "minimum");
               for Y of F.Arguments'[0.5 * Yc, Upper] loop
                  declare
                     R : constant E.Result := E.Alternate_Depth (S, Y, Q, G);
                  begin
                     if R.Success then
                        Assert ((Y - Yc) * (R.Value - Yc) < 0.0, "opposite branch");
                        Near (E.Specific_Energy (S, R.Value, Q, G).Value,
                              E.Specific_Energy (S, Y, Q, G).Value);
                        Near (E.Alternate_Depth (S, R.Value, Q, G).Value, Y, 4096.0);
                     else Assert (S.Kind = Circular and R.Fault.Kind = No_Value, "circle limit");
                     end if;
                  end;
               end loop;
            end;
         end loop;
         for Y of F.Arguments'[0.1, 0.5, 1.0] loop
            Assert (E.Specific_Energy (S, Y, 0.0, G).Value = Y, "zero flow");
            Assert (not E.Alternate_Depth (S, Y, 0.0, G).Success, "positive flow needed");
         end loop;
         for En of F.Arguments'[0.3, 0.8, 1.0] loop
            declare
               Q : constant Real := E.Max_Discharge_At_Energy (S, En, G).Value;
               Y : constant Real := E.Flow.Critical_Flow.Critical_Depth (S, Q, G).Value;
            begin
               Near (E.Minimum_Specific_Energy (S, Q, G).Value, En);
               Near (E.Energy_Discharge (S, Y, En, G).Value, Q);
               Assert (E.Energy_Discharge (S, 0.99 * Y, En, G).Value < Q and then
                       E.Energy_Discharge (S, 1.01 * Y, En, G).Value < Q, "maximum");
            end;
         end loop;
      end loop;
      end Properties;
      --  Given invalid and extreme inputs, when called, then Rust errors and forms hold.
      procedure Edges is
         use E.Shapes;
         S : constant E.Shapes.Section := (Rectangular, 3.0);
         procedure Bad (R : E.Result; Name, Reason : String) is
         begin
            Assert (not R.Success and then Message (R.Fault) =
              "invalid input " & Name & ": " & Reason, "error order and text");
         end Bad;
      begin
         Bad (E.Specific_Energy ((Rectangular, 0.0), 0.0, -1.0, 0.0),
              "width", "must be greater than 0");
         Bad (E.Alternate_Depth (S, 1.0, 0.0, 0.0), "discharge", "must be greater than 0");
         Bad (E.Energy_Discharge (S, 1.0, 0.5, 0.0), "energy", "must be at least the depth");
         Bad (E.Max_Discharge_At_Energy (S, 0.0, 0.0), "energy", "must be greater than 0");
         Assert (E.Energy_Discharge (S, 1.0, 1.0, 8.0).Value = 0.0, "zero velocity");
         Assert (not E.Alternate_Depth ((Circular, 1.2), 0.01, 0.1, 9.80665).Success,
                 "no circular alternate");
         Assert (E.Specific_Energy (S, 1.0, 5.0e19, 9.80665).Success, "velocity form");
         if Real'Digits <= 6 then
            Assert (not E.Specific_Energy (S, 1.0e-4, 5.0e19, 9.80665).Success, "overflow");
         end if;
         for En of F.Arguments'[0.1, 1.0, 7.5] loop
            declare
               Y : constant Real := 2.0 * En / 3.0;
               Want : constant Real := 3.0 * E.Math.Sqrt (9.80665) * Y * E.Math.Sqrt (Y);
            begin
               Assert (abs (E.Max_Discharge_At_Energy (S, En, 9.80665).Value - Want)
                       <= 64.0 * E.Math.Epsilon * Want, "rectangular maximum");
            end;
         end loop;
      end Edges;
   end Checks;
   package E32 is new Checks (Float, "_f32");
   package E64 is new Checks (Long_Float, "");
   --  Given identical Float inputs, when both types run, then the Rust 64-epsilon bound holds.
   procedure Compare is
      use E32.E.Shapes;
      Small : constant array (1 .. 4) of E32.E.Shapes.Section :=
        [(Rectangular, 3.0), (Trapezoidal, 2.0, 1.5), (Triangular, 0.75), (Circular, 1.2)];
      Large : constant array (1 .. 4) of E64.E.Shapes.Section :=
        [(E64.E.Shapes.Rectangular, 3.0), (E64.E.Shapes.Trapezoidal, 2.0, 1.5),
         (E64.E.Shapes.Triangular, 0.75), (E64.E.Shapes.Circular, Long_Float (Float'(1.2)))];
      G : constant Float := 9.80665;
   begin
      for I in Small'Range loop
         for Y of E32.F.Arguments'[0.2, 0.4, 0.8] loop
            for Alternate in Boolean loop
               declare
                  A : constant Float := (if Alternate then
                    E32.E.Alternate_Depth (Small (I), Y, 0.1, G).Value else
                    E32.E.Specific_Energy (Small (I), Y, 0.1, G).Value);
                  B : constant Long_Float := (if Alternate then
                    E64.E.Alternate_Depth (Large (I), Long_Float (Y),
                      Long_Float (Float'(0.1)), Long_Float (G)).Value else
                    E64.E.Specific_Energy (Large (I), Long_Float (Y),
                      Long_Float (Float'(0.1)), Long_Float (G)).Value);
               begin
                  Assert (abs (Long_Float (A) - B) <=
                    64.0 * Long_Float (Float'Model_Epsilon) * abs B, "equal input precision");
               end;
            end loop;
         end loop;
      end loop;
   end Compare;
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      E32.Replay;
      E64.Replay;
      E32.Properties;
      E64.Properties;
      E32.Edges;
      E64.Edges;
      Compare;
   end Properties;
end Energy_Tests;
