with Ada.Strings.Fixed;
with Ricemath_Fluid_Channel.Jump;
with Ricemath_Fluid_Channel.Profile_Class;
with Ricemath_Fluid_Channel.Step;
with Ricemath_Fluid_Channel.Types;
separate (Crate_Tests)
package body Missing_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   package Checks is
      package J is new Ricemath_Fluid_Channel.Jump (Real);
      package P is new Ricemath_Fluid_Channel.Profile_Class (Real);
      package S is new Ricemath_Fluid_Channel.Step (Real);
      package F is new Fixture_Support (Real);
      procedure Run;
   end Checks;
   package body Checks is
      --  Section of a fixture variant: rect/w, tri/z, circ/d or trap/b/z.
      generic
         with package Sh is new Ricemath_Fluid_Channel.Types (Real);
      function Shape_Of (Variant : String) return Sh.Section;
      function Shape_Of (Variant : String) return Sh.Section is
         use Sh;
         Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
         Second : constant Natural := Ada.Strings.Fixed.Index (Variant, "/", Slash + 1);
         D : constant Real := Real (F.Number
           (Variant (Slash + 1 .. (if Second = 0 then Variant'Last else Second - 1))));
         Kind : constant String := Variant (Variant'First .. Slash - 1);
      begin
         return (if Kind = "rect" then (Rectangular, D) elsif Kind = "tri" then (Triangular, D)
                 elsif Kind = "circ" then (Circular, D) else
                   (Trapezoidal, D, Real (F.Number (Variant (Second + 1 .. Variant'Last)))));
      end Shape_Of;
      function Jump_Shape is new Shape_Of (J.Shapes);
      function Class_Shape is new Shape_Of (P.Shapes);
      function Step_Shape is new Shape_Of (S.Gvf.Shapes);
      function Same (R : J.Result) return F.Result is
        (if R.Success then (True, R.Value) else (False, R.Fault));
      function Same (R : P.Normal.Result) return F.Result is
        (if R.Success then (True, R.Value) else (False, R.Fault));
      function Same (R : P.Result) return F.Result is
        (if R.Success then (True, Real (P.Profile'Pos (R.Value) + 1)) else (False, R.Fault));
      Which : Positive := 1;
      function Evaluate (Variant : String; A : F.Arguments) return F.Result is
      begin
         case Which is
            when 1 => return Same (P.Normal.Normal_Depth
              (Class_Shape (Variant), A (1), A (2), A (3), A (4)));
            when 2 => return Same (P.Normal.Chezy_Normal_Depth
              (Class_Shape (Variant), A (1), A (2), A (3)));
            when 3 => return Same (J.Specific_Force (Jump_Shape (Variant), A (1), A (2), A (3)));
            when 4 => return Same (J.Sequent_Depth (Jump_Shape (Variant), A (1), A (2), A (3)));
            when 5 => return Same (J.Jump_Head_Loss (Jump_Shape (Variant), A (1), A (2), A (3)));
            when 6 => return Same (P.Classify
              (Class_Shape (Variant), A (1), A (2), A (3), A (4), A (5), A (6)));
            when others =>
               declare
                  M : constant Natural := Natural (A (8));
                  Xs : S.Real_Array (1 .. M);
                  Ds : S.Real_Array (1 .. M);
                  R : S.Result;
               begin
                  for I in Xs'Range loop Xs (I) := A (7) * Real (I); end loop;
                  S.Standard_Step_Profile (Step_Shape (Variant),
                    A (1), A (2), A (3), A (4), A (5), A (6), Xs, Ds, R);
                  return (if R.Success then (True, R.Value) else (False, R.Fault));
               end;
         end case;
      end Evaluate;
      procedure Replay is
         Names : constant array (1 .. 7) of Text := [To_Text ("normal_depth"),
           To_Text ("chezy_normal_depth"), To_Text ("specific_force"),
           To_Text ("sequent_depth"), To_Text ("jump_head_loss"),
           To_Text ("profile_class"), To_Text ("step_profile")];
         Counts : constant array (1 .. 7) of Natural := [83, 79, 127, 92, 92, 86, 28];
      begin
         --  Given the reference files, when each new function replays, then O, X and errors agree.
         for I in Names'Range loop
            Which := I;
            declare
               Path : constant String :=
                 (if I <= 5 then "tests/fixtures/values"
                  elsif I = 6 then "tests/data/profile_class" else "tests/data/step_profile");
               Data : constant F.Table := F.Read (Path & Suffix & ".tsv");
               Name : constant String :=
                 (if I = 7 then "standard_step_profile" else Image (Names (I)));
            begin
               Assert (F.Replay (Data, Name, Evaluate'Access) = Counts (I), "rows: " & Name);
            end;
         end loop;
      end Replay;
      --  Given invalid input, when called, then the Rust error text is returned.
      procedure Errors is
         Rect : constant J.Shapes.Section := (J.Shapes.Rectangular, 3.0);
         R : J.Result;
      begin
         R := J.Sequent_Depth (Rect, 1.0, 0.0, 9.81);
         Assert (not R.Success and then Message (R.Fault) = "invalid input discharge: must be greater than 0",
                 "sequent discharge");
         R := J.Specific_Force (Rect, 1.0, -1.0, 9.81);
         Assert (not R.Success and then Message (R.Fault) = "invalid input discharge: must be at least 0",
                 "force discharge");
         R := J.Jump_Head_Loss (Rect, 0.0, 1.0, 9.81);
         Assert (not R.Success, "head loss depth");
         declare
            N : constant P.Normal.Result :=
              P.Normal.Normal_Depth ((P.Shapes.Rectangular, 3.0), 1.0, 0.013, 0.0, 1.0);
            C : constant P.Normal.Result :=
              P.Normal.Chezy_Normal_Depth ((P.Shapes.Rectangular, 3.0), 1.0, -1.0, 0.001);
         begin
            Assert (not N.Success and then Message (N.Fault) = "invalid input slope: must be greater than 0",
                    "normal slope");
            Assert (not C.Success and then Message (C.Fault) = "invalid input c: must be greater than 0",
                    "chezy c");
         end;
         declare
            Xs : constant S.Real_Array := [1.0, 1.0];
            Ds : S.Real_Array (1 .. 2);
            O : S.Result;
         begin
            S.Standard_Step_Profile ((S.Gvf.Shapes.Rectangular, 3.0),
              1.0, 0.013, 0.001, 1.0, 9.81, 0.85, Xs, Ds, O);
            Assert (not O.Success and then Message (O.Fault) =
              "invalid input stations: must be finite, not empty, not zero, of one sign and growing in size",
              "stations");
         end;
      end Errors;
      procedure Run is
      begin
         Replay; Errors;
      end Run;
   end Checks;
   package F32 is new Checks (Float, "_f32");
   package F64 is new Checks (Long_Float, "");
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Run; F64.Run;
   end Properties;
end Missing_Tests;
