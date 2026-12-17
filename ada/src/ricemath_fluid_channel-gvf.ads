with Ricemath_Fluid_Channel.Flow;
--  SPARK_Mode is Off: GVF uses floating-point arithmetic and elementary functions.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Gvf with SPARK_Mode => Off is
   package Flow is new Ricemath_Fluid_Channel.Flow (Real);
   package Shapes renames Flow.Shapes;
   package Math renames Flow.Math;
   subtype Result is Flow.Result;
   --  Sf=(nQ/(k*A*R^(2/3)))^2, dimensionless, in consistent Manning units.
   --  Invalid_Input: geometry, Q>=0, n>0, k>0, finite; No_Value: nonfinite result.
   function Friction_Slope (Item : Shapes.Section; Depth, Discharge, N, K : Real) return Result;
   --  dy/dx=(slope-Sf)/(1-Fr^2), dimensionless; x is along flow.
   --  Invalid_Input: geometry, Q>=0, n>0, finite slope, k>0, g>0 in order.
   --  No_Value: critical flow or nonfinite arithmetic. Use consistent length/time.
   function Gvf_Slope
     (Item : Shapes.Section; Depth, Discharge, N, Slope, K, G : Real) return Result;
   --  Sum (E1-E0)/(slope-(Sf0+Sf1)/2) over equal depth increments; signed length.
   --  Invalid_Input: section, Q/n/k/g>0, finite slope, positive finite depths,
   --  steps>=1, circular depth<=diameter. No_Value: zero denominator or nonfinite result.
   subtype Step_Count is Long_Long_Integer range 0 .. 2 ** 32 - 1;
   function Direct_Step_Length (Item : Shapes.Section; Discharge, N, Slope, K, G,
      Depth_Start, Depth_End : Real; Steps : Step_Count) return Result;
   --  Shared checks in Rust order: Q, n, slope, k, g; Invalid_Input names the input.
   --  Q is volume/time, g is length/time^2; n/k must match the length and time units.
   function Check_Inputs (Discharge, N, Slope, K, G : Real;
                          Positive : Boolean := True) return Result;
   --  Shared E=y+(Q/A)^2/(g+g), length; geometry errors pass through.
   --  Inputs are checked by callers. Arithmetic may be nonfinite, as in Rust closures.
   function Energy (Item : Shapes.Section; Depth, Discharge, G : Real) return Result;
end Ricemath_Fluid_Channel.Gvf;
