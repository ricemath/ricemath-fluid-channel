with AUnit.Assertions;
with Crate_Tests;
with Ricemath_Fluid_Channel.Expansion;
package body Expansion_Tests is
   use AUnit.Assertions;
   use Ricemath_Fluid_Channel;

   --  Given the tables of tests/shapes.rs and tests/sediment.rs, when every row is
   --  evaluated, then each result is within the Rust relative bound.
   generic
      type Real is digits <>;
      Relative : Long_Float;
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F is new Crate_Tests.Fixture_Support (Real);
      package S is new Ricemath_Fluid_Channel.Expansion (Real);
      function V (R : S.Result) return Long_Float is (Long_Float (R.Value));
      type Kind is
        (Parabola_Area, Parabola_Wetted_Perimeter, Parabola_Top_Width, Parabola_Hydraulic_Radius,
         Compound_Flow_Area, Compound_Wetted_Perimeter, Compound_Top_Width, Compound_Hydraulic_Radius,
         Compound_Conveyance_Dcm, Compound_Conveyance_Scm, Shields_Parameter,
         Critical_Shear_Stress, Bedload_Mpm, Bedload_Eb);
      use S;
      Count : Natural := 0;
   begin
      for Path in 1 .. 2 loop
         declare
            Data : constant F.Table :=
              F.Read ("tests/data/" & (if Path = 1 then "shapes" else "sediment") & ".tsv");
         begin
            for Item of Data.Rows loop
               declare
                  Name : constant String := F.Field (Data, Item, "function");
                  Want : constant Long_Float := F.Number (F.Field (Data, Item, "o"));
                  function A (I : Positive) return Real is
                    (if Item.Fields (I + 1) = "-" then 0.0
                     else Real (F.Number (Item.Fields (I + 1))));
                  function C return S.Compound is (A (1), A (2), A (3), A (4), A (5));
                  Got : constant Long_Float :=
                    (case Kind'Value (Name) is
        when Parabola_Area => V (Parabola_Area (A (1), A (2))),
        when Parabola_Wetted_Perimeter => V (Parabola_Wetted_Perimeter (A (1), A (2))),
        when Parabola_Top_Width => V (Parabola_Top_Width (A (1), A (2))),
        when Parabola_Hydraulic_Radius => V (Parabola_Hydraulic_Radius (A (1), A (2))),
        when Compound_Flow_Area => V (Compound_Flow_Area (C, A (6))),
        when Compound_Wetted_Perimeter => V (Compound_Wetted_Perimeter (C, A (6))),
        when Compound_Top_Width => V (Compound_Top_Width (C, A (6))),
        when Compound_Hydraulic_Radius => V (Compound_Hydraulic_Radius (C, A (6))),
        when Compound_Conveyance_Dcm => V (Compound_Conveyance_Dcm (C, A (6), A (7), A (8), A (9))),
        when Compound_Conveyance_Scm => V (Compound_Conveyance_Scm (C, A (6), A (7), A (8), A (9))),
        when Shields_Parameter => V (Shields_Parameter (A (1), A (3), A (4), A (5), A (6))),
        when Critical_Shear_Stress => V (Critical_Shear_Stress (A (2), A (3), A (4), A (5), A (6))),
        when Bedload_Mpm => V (Bedload_Mpm (A (1), A (2), A (3), A (4), A (5), A (6))),
        when Bedload_Eb => V (Bedload_Eb (A (1), A (2), A (3), A (4), A (5), A (6), A (7))));
               begin
                  Assert (abs (Got - Want) <= Relative * abs Want, Name);
                  Count := Count + 1;
               end;
            end loop;
         end;
      end loop;
      Assert (Count = 64, "row count");
   end Replay;

   procedure Replay_32 is new Replay (Float, 2.0e-5);
   procedure Replay_64 is new Replay (Long_Float, 1.0e-13);

   --  Given bad inputs or a bed at rest, then the input is named as in Rust, or the load is 0.
   procedure Test_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package S is new Ricemath_Fluid_Channel.Expansion (Long_Float);
      procedure Rejects (R : S.Result; Name : String) is
      begin
         Assert (not R.Success and then Image (R.Fault.Name) = Name, Name);
      end Rejects;
      Rest : constant S.Result := S.Bedload_Mpm (0.4, 0.047, 2650.0, 1000.0, 0.002, 9.81);
   begin
      Rejects (S.Compound_Flow_Area ((4.0, 1.0, 1.0, 10.0, 6.0), -1.0), "depth");
      Rejects (S.Parabola_Hydraulic_Radius (1.0, 0.0), "depth");
      Rejects (S.Shields_Parameter (1.0, 1000.0, 1000.0, 0.002, 9.81), "sediment_density");
      Assert (Rest.Success and then Rest.Value = 0.0, "no transport");
   end Test_Edges;

   overriding function Name (T : Expansion_Test_Case) return AUnit.Message_String is
     (AUnit.Format ("expansion"));

   overriding procedure Register_Tests (T : in out Expansion_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_32'Access, "expansion replay, Float");
      Register_Routine (T, Replay_64'Access, "expansion replay, Long_Float");
      Register_Routine (T, Test_Edges'Access, "expansion edge cases");
   end Register_Tests;
end Expansion_Tests;
