with Ricemath_Fluid_Channel.Flow;
--  SPARK_Mode is Off: uniform-flow functions use float arithmetic and cbrt/sqrt.
--  Port of src/uniform.rs. Use one consistent set of units per call.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Uniform with SPARK_Mode => Off is
   package Flow is new Ricemath_Fluid_Channel.Flow (Real);
   package Shapes renames Flow.Shapes;
   package Math renames Flow.Math;
   subtype Result is Flow.Result;
   --  Q=(k/n)*A*R^(2/3)*sqrt(S), volume/time. n, k > 0; S >= 0 (no unit).
   --  Invalid_Input: geometry, n, slope, k in that order. No_Value: nonfinite result.
   function Manning_Discharge (Item : Shapes.Section; Depth, N, Slope, K : Real)
     return Result;
   --  Q=c*A*sqrt(R*S), volume/time. c > 0 (length^(1/2)/time); S >= 0.
   --  Invalid_Input: geometry, c, slope in that order. No_Value: nonfinite result.
   function Chezy_Discharge (Item : Shapes.Section; Depth, C, Slope : Real)
     return Result;
   --  Sc=(n*Q/(k*A*R^(2/3)))^2 at the critical depth, no unit.
   --  Invalid_Input: section, Q, n, k, g > 0 in that order.
   --  No_Value: unrepresentable depth or nonfinite result. No_Convergence: solver limit.
   function Critical_Slope (Item : Shapes.Section; Discharge, N, K, G : Real)
     return Result;
   --  n=k*A*R^(2/3)*sqrt(S)/Q, Manning roughness. Q, S, k > 0.
   --  Invalid_Input: geometry, Q, slope, k in that order. No_Value: nonfinite result.
   function Manning_Roughness (Item : Shapes.Section; Depth, Discharge, Slope, K : Real)
     return Result;
   --  C=Q/(A*sqrt(R*S)), length^(1/2)/time. Q, S > 0.
   --  Invalid_Input: geometry, Q, slope in that order. No_Value: nonfinite result.
   function Chezy_Coefficient (Item : Shapes.Section; Depth, Discharge, Slope : Real)
     return Result;
   --  tau=density*g*R*S, pressure (Pa in SI). S >= 0; density, g > 0.
   --  Invalid_Input: geometry, slope, density, g in that order. No_Value: nonfinite result.
   function Mean_Boundary_Shear_Stress
     (Item : Shapes.Section; Depth, Slope, Density, G : Real) return Result;
end Ricemath_Fluid_Channel.Uniform;
