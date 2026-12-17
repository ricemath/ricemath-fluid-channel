with Ricemath_Fluid_Channel.Flow;
--  SPARK_Mode is Off: the functions use float arithmetic.
--  Port of src/shapes.rs: parabolic and compound sections. Use one set of units.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Compound_Sections with SPARK_Mode => Off is
   package Flow is new Ricemath_Fluid_Channel.Flow (Real);
   subtype Result is Flow.Result;

   --  Trapezoidal main channel plus a flat floodplain on each side at Bank_Height.
   type Compound is record
      Bottom_Width, Side_Slope, Bank_Height, Left_Width, Right_Width : Real := 0.0;
   end record;

   --  Parabola: half width C*sqrt(y). C > 0, Depth >= 0 (> 0 for the radius).
   function Parabola_Area (C, Depth : Real) return Result;
   function Parabola_Top_Width (C, Depth : Real) return Result;
   function Parabola_Wetted_Perimeter (C, Depth : Real) return Result;
   function Parabola_Hydraulic_Radius (C, Depth : Real) return Result;

   --  Depth is from the main-channel invert.
   function Compound_Flow_Area (C : Compound; Depth : Real) return Result;
   function Compound_Wetted_Perimeter (C : Compound; Depth : Real) return Result;
   function Compound_Top_Width (C : Compound; Depth : Real) return Result;
   function Compound_Hydraulic_Radius (C : Compound; Depth : Real) return Result;
   --  Conveyance by the divided-channel (DCM) and single-channel (SCM) methods.
   function Compound_Conveyance_Dcm
     (C : Compound; Depth, N_Main, N_Plain, K : Real) return Result;
   function Compound_Conveyance_Scm
     (C : Compound; Depth, N_Main, N_Plain, K : Real) return Result;
end Ricemath_Fluid_Channel.Compound_Sections;
