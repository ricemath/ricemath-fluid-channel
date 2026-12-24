with Ricemath_Fluid_Channel.Uniform;
with Ricemath_Fluid_Channel.Weir;
separate (Crate_Tests)
package body Uniform_Weir_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   package Checks is
      package U is new Ricemath_Fluid_Channel.Uniform (Real);
      package W is new Ricemath_Fluid_Channel.Weir (Real);
      package F is new Fixture_Support (Real);
      procedure Run;
   end Checks;
   package body Checks is
      use U.Shapes;
      Names : constant array (1 .. 13) of Text :=
        [To_Text ("manning_discharge"), To_Text ("chezy_discharge"),
         To_Text ("critical_slope"), To_Text ("rectangular_weir_discharge"),
         To_Text ("v_notch_weir_discharge"), To_Text ("broad_crested_weir_discharge"),
         To_Text ("rectangular_weir_head"), To_Text ("manning_roughness"),
         To_Text ("chezy_coefficient"), To_Text ("mean_boundary_shear_stress"),
         To_Text ("trapezoidal_weir_discharge"), To_Text ("trapezoidal_weir_head"),
         To_Text ("v_notch_weir_head")];
      Counts : constant array (Names'Range) of Natural :=
        [131, 127, 55, 25, 32, 25, 23, 37, 33, 37, 11, 11, 11];
      Which : Positive := 1;
      function Evaluate (Variant : String; A : F.Arguments) return F.Result is
         Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
         Second : constant Natural :=
           (if Slash = 0 then 0 else Ada.Strings.Fixed.Index (Variant, "/", Slash + 1));
         D : constant Real := (if Slash = 0 then 1.0 else Real (F.Number
           (Variant (Slash + 1 .. (if Second = 0 then Variant'Last else Second - 1)))));
         Kind : constant String :=
           (if Slash = 0 then "rect" else Variant (Variant'First .. Slash - 1));
         S : constant U.Shapes.Section :=
           (if Kind = "rect" then (Rectangular, D) elsif Kind = "tri" then (Triangular, D)
            elsif Kind = "circ" then (Circular, D) else
              (Trapezoidal, D, Real (F.Number (Variant (Second + 1 .. Variant'Last)))));
         --  Each package has its own Result type, so each conversion has its own body.
         function From_U (R : U.Result) return F.Result is
         begin
            if R.Success then
               return (Success => True, Value => R.Value);
            else
               return (Success => False, Fault => R.Fault);
            end if;
         end From_U;
         function From_W (R : W.Result) return F.Result is
         begin
            if R.Success then
               return (Success => True, Value => R.Value);
            else
               return (Success => False, Fault => R.Fault);
            end if;
         end From_W;
      begin
         case Which is
            when 1 => return From_U (U.Manning_Discharge (S, A (1), A (2), A (3), A (4)));
            when 2 => return From_U (U.Chezy_Discharge (S, A (1), A (2), A (3)));
            when 3 => return From_U (U.Critical_Slope (S, A (1), A (2), A (3), A (4)));
            when 4 => return From_W (W.Rectangular_Weir_Discharge (A (1), A (2), A (3), A (4)));
            when 5 => return From_W (W.V_Notch_Weir_Discharge (A (1), A (2), A (3), A (4)));
            when 6 => return From_W (W.Broad_Crested_Weir_Discharge (A (1), A (2), A (3), A (4)));
            when 7 => return From_W (W.Rectangular_Weir_Head (A (1), A (2), A (3), A (4)));
            when 8 => return From_U (U.Manning_Roughness (S, A (1), A (2), A (3), A (4)));
            when 9 => return From_U (U.Chezy_Coefficient (S, A (1), A (2), A (3)));
            when 10 => return From_U (U.Mean_Boundary_Shear_Stress (S, A (1), A (2), A (3), A (4)));
            when 11 => return From_W (W.Trapezoidal_Weir_Discharge (A (1), A (2), A (3), A (4), A (5)));
            when 12 => return From_W (W.Trapezoidal_Weir_Head (A (1), A (2), A (3), A (4), A (5)));
            when others => return From_W (W.V_Notch_Weir_Head (A (1), A (2), A (3), A (4)));
         end case;
      end Evaluate;
      procedure Bad (Ok : Boolean; Fault : Error; Name, Reason : String) is
      begin
         Assert (not Ok and then Message (Fault) =
           "invalid input " & Name & ": " & Reason, "error order and text");
      end Bad;
      procedure Bad (R : U.Result; Name, Reason : String) is
      begin
         Bad (R.Success, (if R.Success then Invalid_Input_Error ("", "") else R.Fault),
              Name, Reason);
      end Bad;
      procedure Bad (R : W.Result; Name, Reason : String) is
      begin
         Bad (R.Success, (if R.Success then Invalid_Input_Error ("", "") else R.Fault),
              Name, Reason);
      end Bad;
      procedure Run is
         S : constant U.Shapes.Section := (Rectangular, 4.0);
         G : constant Real := Real (Long_Float'(9.80665));
         Q : U.Result;
      begin
         --  Given the uniform and weir fixtures, when replayed, then every row passes.
         for I in Names'Range loop
            Which := I;
            declare
               Path : constant String :=
                 (if I <= 7 then "tests/fixtures/values"
                  elsif I <= 10 then "tests/data/uniform_inverse"
                  else "tests/data/weir_heads");
               Data : constant F.Table := F.Read (Path & Suffix & ".tsv");
            begin
               Assert (F.Replay (Data, Image (Names (I)), Evaluate'Access) = Counts (I), "rows: " & Image (Names (I)));
            end;
         end loop;
         --  Given Rust doc examples, when evaluated, then the Rust values hold.
         Q := U.Manning_Discharge (S, 2.0, Real (Long_Float'(0.013)),
                                   Real (Long_Float'(0.001)), 1.0);
         Assert (Q.Success and then abs (Q.Value - 1.0 / 0.013 * 8.0 * U.Math.Sqrt (0.001))
                 <= 64.0 * U.Math.Epsilon * Q.Value, "manning doc example");
         Assert (U.Chezy_Discharge (S, 2.0, 32.0, 0.0).Value = 0.0, "zero slope");
         --  Given invalid inputs, when called, then Rust error order and texts hold.
         Bad (U.Manning_Discharge ((Rectangular, 0.0), 0.0, 0.0, -1.0, 0.0),
              "width", "must be greater than 0");
         Bad (U.Manning_Discharge (S, 1.0, 0.0, -1.0, 0.0), "n", "must be greater than 0");
         Bad (U.Manning_Discharge (S, 1.0, 0.01, -1.0, 0.0), "slope", "must be at least 0");
         Bad (U.Manning_Discharge (S, 1.0, 0.01, 0.0, 0.0), "k", "must be greater than 0");
         Bad (U.Critical_Slope (S, 0.0, 0.0, 0.0, 0.0), "discharge", "must be greater than 0");
         Bad (U.Manning_Roughness (S, 1.0, 1.0, 0.0, 1.0), "slope", "must be greater than 0");
         Bad (U.Mean_Boundary_Shear_Stress (S, 1.0, 0.0, 0.0, G), "density",
              "must be greater than 0");
         --  Given a round trip, when inverted, then the input returns.
         Q := U.Manning_Discharge (S, 0.5, 0.013, 0.001, 1.0);
         Assert (abs (U.Manning_Roughness (S, 0.5, Q.Value, 0.001, 1.0).Value - 0.013)
                 <= 64.0 * U.Math.Epsilon * 0.013, "manning roundtrip");
         Q := U.Chezy_Discharge (S, 0.5, 50.0, 0.001);
         Assert (abs (U.Chezy_Coefficient (S, 0.5, Q.Value, 0.001).Value - 50.0)
                 <= 64.0 * U.Math.Epsilon * 50.0, "chezy roundtrip");
         Assert (abs (U.Mean_Boundary_Shear_Stress (S, 2.0, 0.001, 1000.0, 9.81).Value
                 - 9.81) <= 64.0 * U.Math.Epsilon * 9.81, "shear");
         Assert (U.Critical_Slope (S, 1.0, 0.013, 1.0, G).Value > 0.0, "critical slope");
         --  Given weirs, when inverted, then head returns and errors keep their order.
         declare
            Qw : constant W.Result := W.Rectangular_Weir_Discharge (2.0, 0.3, 0.62, G);
            Qt : constant W.Result := W.Trapezoidal_Weir_Discharge (2.0, 0.25, 0.3, 0.62, G);
            Qv : constant W.Result := W.V_Notch_Weir_Discharge (1.2, 0.3, 0.58, G);
         begin
            Assert (abs (W.Rectangular_Weir_Head (2.0, Qw.Value, 0.62, G).Value - 0.3)
                    <= 256.0 * W.Math.Epsilon * 0.3, "rect head");
            Assert (abs (W.Trapezoidal_Weir_Head (2.0, 0.25, Qt.Value, 0.62, G).Value - 0.3)
                    <= 256.0 * W.Math.Epsilon * 0.3, "trap head");
            Assert (abs (W.V_Notch_Weir_Head (1.2, Qv.Value, 0.58, G).Value - 0.3)
                    <= 256.0 * W.Math.Epsilon * 0.3, "v head");
            Assert (W.Trapezoidal_Weir_Head (2.0, 0.25, 0.0, 0.62, G).Value = 0.0, "zero Q");
         end;
         Bad (W.Rectangular_Weir_Discharge (0.0, -1.0, 0.0, 0.0), "width",
              "must be greater than 0");
         Bad (W.V_Notch_Weir_Discharge (W.Math.Pi, 1.0, 1.0, 1.0), "angle",
              "must be greater than 0 and less than pi");
         Bad (W.V_Notch_Weir_Head (1.0, -1.0, 1.0, 1.0), "discharge", "must be at least 0");
         Bad (W.Trapezoidal_Weir_Discharge (1.0, -1.0, -1.0, 1.0, 1.0), "side_slope",
              "must be at least 0");
         Bad (W.Broad_Crested_Weir_Discharge (1.0, 1.0, 0.0, 0.0), "cd",
              "must be greater than 0");
      end Run;
   end Checks;
   package C32 is new Checks (Float, "_f32");
   package C64 is new Checks (Long_Float, "");
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C32.Run; C64.Run;
   end Properties;
end Uniform_Weir_Tests;
