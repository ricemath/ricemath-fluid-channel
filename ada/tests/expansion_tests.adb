with AUnit.Assertions;
with Crate_Tests;
with Ricemath_Fluid_Channel.Compound_Sections;
with Ricemath_Fluid_Channel.Sediment;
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
      package S is new Ricemath_Fluid_Channel.Compound_Sections (Real);
      package B is new Ricemath_Fluid_Channel.Sediment (Real);
      --  A failed result raises on the Value component, which fails the test.
      function V (R : S.Result) return Long_Float is (Long_Float (R.Value));
      function V (R : B.Result) return Long_Float is (Long_Float (R.Value));
      Paths : constant array (1 .. 2) of access constant String :=
        [new String'("tests/data/shapes.tsv"), new String'("tests/data/sediment.tsv")];
      Count : Natural := 0;
   begin
      for Path of Paths loop
         declare
            Data : constant F.Table := F.Read (Path.all);
         begin
            for Item of Data.Rows loop
               declare
                  Name : constant String := F.Field (Data, Item, "function");
                  Want : constant Long_Float := F.Number (F.Field (Data, Item, "o"));
                  function A (I : Positive) return Real is
                    (if Item.Fields (I + 1) = "-" then 0.0
                     else Real (F.Number (Item.Fields (I + 1))));
                  function C return S.Compound is (A (1), A (2), A (3), A (4), A (5));
                  function Is_A (Text : String) return Boolean is (Name = Text);
                  Got : constant Long_Float :=
                    (if Is_A ("parabola_area") then V (S.Parabola_Area (A (1), A (2)))
                     elsif Is_A ("parabola_wetted_perimeter")
                     then V (S.Parabola_Wetted_Perimeter (A (1), A (2)))
                     elsif Is_A ("parabola_top_width") then V (S.Parabola_Top_Width (A (1), A (2)))
                     elsif Is_A ("parabola_hydraulic_radius")
                     then V (S.Parabola_Hydraulic_Radius (A (1), A (2)))
                     elsif Is_A ("compound_flow_area") then V (S.Compound_Flow_Area (C, A (6)))
                     elsif Is_A ("compound_wetted_perimeter")
                     then V (S.Compound_Wetted_Perimeter (C, A (6)))
                     elsif Is_A ("compound_top_width") then V (S.Compound_Top_Width (C, A (6)))
                     elsif Is_A ("compound_hydraulic_radius")
                     then V (S.Compound_Hydraulic_Radius (C, A (6)))
                     elsif Is_A ("compound_conveyance_dcm")
                     then V (S.Compound_Conveyance_Dcm (C, A (6), A (7), A (8), A (9)))
                     elsif Is_A ("compound_conveyance_scm")
                     then V (S.Compound_Conveyance_Scm (C, A (6), A (7), A (8), A (9)))
                     elsif Is_A ("shields_parameter")
                     then V (B.Shields_Parameter (A (1), A (3), A (4), A (5), A (6)))
                     elsif Is_A ("critical_shear_stress")
                     then V (B.Critical_Shear_Stress (A (2), A (3), A (4), A (5), A (6)))
                     elsif Is_A ("bedload_mpm")
                     then V (B.Bedload_Mpm (A (1), A (2), A (3), A (4), A (5), A (6)))
                     elsif Is_A ("bedload_eb")
                     then V (B.Bedload_Eb (A (1), A (2), A (3), A (4), A (5), A (6), A (7)))
                     else raise Program_Error with "unknown " & Name);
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

   --  Given bad inputs, or a shear stress at rest, then the error names the input
   --  as in Rust, or the bed load is 0.
   procedure Test_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package S is new Ricemath_Fluid_Channel.Compound_Sections (Long_Float);
      package B is new Ricemath_Fluid_Channel.Sediment (Long_Float);
      Depth : constant S.Result := S.Compound_Flow_Area ((4.0, 1.0, 1.0, 10.0, 6.0), -1.0);
      Radius : constant S.Result := S.Parabola_Hydraulic_Radius (1.0, 0.0);
      Light : constant B.Result := B.Shields_Parameter (1.0, 1000.0, 1000.0, 0.002, 9.81);
      Rest : constant B.Result := B.Bedload_Mpm (0.4, 0.047, 2650.0, 1000.0, 0.002, 9.81);
      Huge : constant B.Result := B.Bedload_Mpm (1.0e300, 0.047, 2650.0, 1000.0, 0.002, 9.81);
   begin
      Assert (not Depth.Success and then Image (Depth.Fault.Name) = "depth", "depth");
      Assert (not Radius.Success and then Image (Radius.Fault.Name) = "depth", "radius");
      Assert (not Light.Success and then Image (Light.Fault.Name) = "sediment_density", "density");
      Assert (Rest.Success and then Rest.Value = 0.0, "no transport");
      Assert (not Huge.Success and then Huge.Fault.Kind = No_Value, "no value");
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
