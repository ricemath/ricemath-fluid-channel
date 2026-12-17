with AUnit.Assertions;
with Crate_Tests;
with Ricemath_Fluid_Channel.Compound_Sections;
with Ricemath_Fluid_Channel.Sediment;
package body Expansion_Tests is
   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ricemath_Fluid_Channel;

   --  Given the tables of tests/shapes.rs and tests/sediment.rs, when every row is
   --  evaluated, then each result is within the Rust relative bound.
   generic
      type Real is digits <>;
      Relative : Long_Float;
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F is new Crate_Tests.Fixture_Support (Real);
      package S is new Ricemath_Fluid_Channel.Compound_Sections (Real);
      package B is new Ricemath_Fluid_Channel.Sediment (Real);
      Shapes : constant F.Table := F.Read ("tests/data/shapes.tsv");
      Loads : constant F.Table := F.Read ("tests/data/sediment.tsv");

      procedure Near (Got : S.Result; Want : Long_Float; Name : String) is
      begin
         Assert (Got.Success and then
                 abs (Long_Float (Got.Value) - Want) <= Relative * abs Want, Name);
      end Near;
   begin
      for Item of Shapes.Rows loop
         declare
            Name : constant String := F.Field (Shapes, Item, "function");
            function A (I : Positive) return Real is
               Text : constant String := Item.Fields (I + 1);
            begin
               return (if Text = "-" then 0.0 else Real (F.Number (Text)));
            end A;
            C : constant S.Compound := (A (1), A (2), A (3), A (4), A (5));
            Got : S.Result;
         begin
            if Name = "" then
               Assert (False, "empty name");
            elsif Name = "parabola_area" then
               Got := S.Parabola_Area (A (1), A (2));
            elsif Name = "parabola_wetted_perimeter" then
               Got := S.Parabola_Wetted_Perimeter (A (1), A (2));
            elsif Name = "parabola_top_width" then
               Got := S.Parabola_Top_Width (A (1), A (2));
            elsif Name = "parabola_hydraulic_radius" then
               Got := S.Parabola_Hydraulic_Radius (A (1), A (2));
            elsif Name = "compound_flow_area" then
               Got := S.Compound_Flow_Area (C, A (6));
            elsif Name = "compound_wetted_perimeter" then
               Got := S.Compound_Wetted_Perimeter (C, A (6));
            elsif Name = "compound_top_width" then
               Got := S.Compound_Top_Width (C, A (6));
            elsif Name = "compound_hydraulic_radius" then
               Got := S.Compound_Hydraulic_Radius (C, A (6));
            elsif Name = "compound_conveyance_dcm" then
               Got := S.Compound_Conveyance_Dcm (C, A (6), A (7), A (8), A (9));
            elsif Name = "compound_conveyance_scm" then
               Got := S.Compound_Conveyance_Scm (C, A (6), A (7), A (8), A (9));
            else
               Assert (False, "unknown " & Name);
            end if;
            Near (Got, F.Number (F.Field (Shapes, Item, "o")), Name);
         end;
      end loop;
      for Item of Loads.Rows loop
         declare
            Name : constant String := F.Field (Loads, Item, "function");
            function A (I : Positive) return Real is
              (Real (F.Number (Item.Fields (I + 1))));
            Got : B.Result;
            Want : constant Long_Float := F.Number (F.Field (Loads, Item, "o"));
         begin
            if Name = "shields_parameter" then
               Got := B.Shields_Parameter (A (1), A (3), A (4), A (5), A (6));
            elsif Name = "critical_shear_stress" then
               Got := B.Critical_Shear_Stress (A (2), A (3), A (4), A (5), A (6));
            elsif Name = "bedload_mpm" then
               Got := B.Bedload_Mpm (A (1), A (2), A (3), A (4), A (5), A (6));
            elsif Name = "bedload_eb" then
               Got := B.Bedload_Eb (A (1), A (2), A (3), A (4), A (5), A (6), A (7));
            else
               Assert (False, "unknown " & Name);
            end if;
            Assert (Got.Success and then
                    abs (Long_Float (Got.Value) - Want) <= Relative * abs Want, Name);
         end;
      end loop;
      Assert (Natural (Shapes.Rows.Length) = 40, "shape rows");
      Assert (Natural (Loads.Rows.Length) = 24, "sediment rows");
   end Replay_All;

   procedure Replay_32 is new Replay_All (Float, 2.0e-5);
   procedure Replay_64 is new Replay_All (Long_Float, 1.0e-13);

   --  Given bad inputs, or a shear stress at rest, then the error names the input
   --  as in Rust, or the bed load is 0.
   procedure Test_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package S is new Ricemath_Fluid_Channel.Compound_Sections (Long_Float);
      package B is new Ricemath_Fluid_Channel.Sediment (Long_Float);
      C : constant S.Compound := (4.0, 1.0, 1.0, 10.0, 6.0);
      Depth : constant S.Result := S.Compound_Flow_Area (C, -1.0);
      Radius : constant S.Result := S.Parabola_Hydraulic_Radius (1.0, 0.0);
      Light : constant B.Result := B.Shields_Parameter (1.0, 1000.0, 1000.0, 0.002, 9.81);
      Rest : constant B.Result := B.Bedload_Mpm (0.4, 0.047, 2650.0, 1000.0, 0.002, 9.81);
      Huge_Load : constant B.Result :=
        B.Bedload_Mpm (1.0e300, 0.047, 2650.0, 1000.0, 0.002, 9.81);
   begin
      Assert (not Depth.Success and then Image (Depth.Fault.Name) = "depth", "depth");
      Assert (not Radius.Success and then Image (Radius.Fault.Name) = "depth", "radius");
      Assert (not Light.Success
              and then Image (Light.Fault.Name) = "sediment_density", "density");
      Assert (Rest.Success and then Rest.Value = 0.0, "no transport");
      Assert (not Huge_Load.Success and then Huge_Load.Fault.Kind = No_Value, "no value");
   end Test_Edges;

   overriding function Name (T : Expansion_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("expansion");
   end Name;

   overriding procedure Register_Tests (T : in out Expansion_Test_Case) is
   begin
      Register_Routine (T, Replay_32'Access, "expansion replay, Float");
      Register_Routine (T, Replay_64'Access, "expansion replay, Long_Float");
      Register_Routine (T, Test_Edges'Access, "expansion edge cases");
   end Register_Tests;
end Expansion_Tests;
