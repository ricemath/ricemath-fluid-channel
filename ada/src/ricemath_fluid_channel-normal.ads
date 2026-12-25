with Ricemath_Fluid_Channel.Flow;
--  SPARK_Mode is Off: normal-depth functions use float arithmetic and a root solver.
--  Port of src/normal.rs. Use one consistent set of units per call.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Normal with SPARK_Mode => Off is
   package Flow is new Ricemath_Fluid_Channel.Flow (Real);
   package Shapes renames Flow.Shapes;
   package Math renames Flow.Math;
   subtype Result is Flow.Result;
   --  Depth with Q=(k/n)*A*R^(2/3)*sqrt(S); a length in the units of the section.
   --  Q, n, S, k > 0 (use k=1 in SI, 1.486 in US units). A circle returns the root
   --  at or below the depth of its largest discharge.
   --  Invalid_Input: section, Q, n, slope, k in that order.
   --  No_Value: Q above a circle's maximum, no bracket, nonfinite result.
   --  No_Convergence: solver limit.
   function Normal_Depth (Item : Shapes.Section; Discharge, N, Slope, K : Real)
     return Result;
   --  Depth with Q=C*A*sqrt(R*S); C in length^(1/2)/time. Q, C, S > 0.
   --  Invalid_Input: section, Q, c, slope in that order. Other errors as Normal_Depth.
   function Chezy_Normal_Depth (Item : Shapes.Section; Discharge, C, Slope : Real)
     return Result;
end Ricemath_Fluid_Channel.Normal;
