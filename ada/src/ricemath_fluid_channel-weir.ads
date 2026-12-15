with Ricemath_Fluid_Channel.Flow;
--  SPARK_Mode is Off: weir functions use float arithmetic and elementary functions.
--  Port of src/weir.rs. Use one consistent set of units per call. Cd and angle
--  have no unit in the formulas; g is length/time^2.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Weir with SPARK_Mode => Off is
   package Flow is new Ricemath_Fluid_Channel.Flow (Real);
   package Math renames Flow.Math;
   subtype Result is Flow.Result;
   --  Q=(2/3)*Cd*b*sqrt(2g)*h^(3/2), volume/time. Invalid_Input: width>0,
   --  head>=0, cd>0, g>0 in that order. No_Value: nonfinite result.
   function Rectangular_Weir_Discharge (Width, Head, Cd, G : Real) return Result;
   --  Q=(8/15)*Cd*tan(a/2)*sqrt(2g)*h^(5/2), volume/time. Invalid_Input: angle
   --  finite and in (0, pi), head>=0, cd>0, g>0. No_Value: nonfinite result.
   function V_Notch_Weir_Discharge (Angle, Head, Cd, G : Real) return Result;
   --  Q=Cd*b*sqrt(g)*(2h/3)^(3/2), volume/time. Errors as the rectangular weir.
   function Broad_Crested_Weir_Discharge (Width, Head, Cd, G : Real) return Result;
   --  h=(3Q/(2*Cd*b*sqrt(2g)))^(2/3), length. Invalid_Input: width>0, Q>=0,
   --  cd>0, g>0 in that order. No_Value: nonfinite result.
   function Rectangular_Weir_Head (Width, Discharge, Cd, G : Real) return Result;
   --  Q=Cd*sqrt(2g)*h^(3/2)*((2/3)*b+(8/15)*z*h), volume/time. Invalid_Input:
   --  width>0, side_slope>=0, head>=0, cd>0, g>0. No_Value: nonfinite result.
   function Trapezoidal_Weir_Discharge (Width, Side_Slope, Head, Cd, G : Real)
     return Result;
   --  Inverse of the trapezoidal discharge, length. Invalid_Input: width>0,
   --  side_slope>=0, Q>=0, cd>0, g>0. Q=0 gives 0. No_Value: no bracket.
   --  No_Convergence: solver limit.
   function Trapezoidal_Weir_Head (Width, Side_Slope, Discharge, Cd, G : Real)
     return Result;
   --  h=(15Q/(8*Cd*tan(a/2)*sqrt(2g)))^(2/5), length. Errors as the V-notch
   --  discharge, with Q>=0 in place of head.
   function V_Notch_Weir_Head (Angle, Discharge, Cd, G : Real) return Result;
end Ricemath_Fluid_Channel.Weir;
