with Ricemath_Fluid_Channel.Flow;
--  SPARK_Mode is Off: energy functions use float arithmetic and elementary functions.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Energy with SPARK_Mode => Off is
   package Flow is new Ricemath_Fluid_Channel.Flow (Real);
   package Shapes renames Flow.Shapes;
   package Math renames Flow.Math;
   subtype Result is Flow.Result;
   --  E=y+(Q/A)^2/(2g), length. Invalid_Input: geometry, Q>=0, g>0,
   --  all finite in that order. No_Value: nonfinite result.
   function Specific_Energy (Item : Shapes.Section; Depth, Discharge, G : Real) return Result;
   --  E(y2)=E(y), length. Invalid_Input: geometry, Q>0, g>0, all finite.
   --  No_Value: nonfinite value or no root within a circle; No_Convergence: solver limit.
   function Alternate_Depth (Item : Shapes.Section; Depth, Discharge, G : Real) return Result;
   --  Emin=E(yc), length. Invalid_Input: section, Q>0, g>0, all finite.
   --  No_Value: nonfinite value or missing root; No_Convergence: solver limit.
   function Minimum_Specific_Energy (Item : Shapes.Section; Discharge, G : Real) return Result;
   --  Q=A*sqrt(2g(E-y)), volume/time. Invalid_Input: geometry, finite E>=y,
   --  finite g>0. No_Value: nonfinite result. Use consistent units throughout.
   function Energy_Discharge (Item : Shapes.Section; Depth, Energy, G : Real) return Result;
   --  Qmax=A*sqrt(gA/T) at y+A/(2T)=E, volume/time. Invalid_Input:
   --  section, E>0, g>0, all finite. No_Value: nonfinite result or missing bracket;
   --  No_Convergence: solver limit. Use consistent length, time and acceleration units.
   function Max_Discharge_At_Energy (Item : Shapes.Section; Energy, G : Real) return Result;
end Ricemath_Fluid_Channel.Energy;
