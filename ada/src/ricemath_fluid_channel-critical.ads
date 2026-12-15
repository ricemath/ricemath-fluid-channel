with Ricemath_Fluid_Channel.Section;
--  Critical flow from src/critical.rs. Use one consistent set of units per call.
--  SPARK_Mode is Off: this unit uses float arithmetic and elementary functions.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Critical
  with SPARK_Mode => Off
is
   package Geometry is new Ricemath_Fluid_Channel.Section (Real);
   package Shapes renames Geometry.Shapes;
   package Math renames Geometry.Math;
   subtype Result is Geometry.Result;
   --  Fr = (Q/A)*sqrt(T/(g*A)). Fr has no unit; Q is a discharge magnitude.
   --  Units: lengths in m, Q in m^3/s, g in m/s^2, or a consistent set.
   --  Invalid_Input: dimensions, depth, discharge (finite and nonnegative), g
   --  (finite and positive), in that order. No_Value: nonfinite result.
   --  A full circle has Fr=0. Zero discharge is allowed.
   function Froude_Number
     (Item : Shapes.Section; Depth, Discharge, G : Real) return Result;
   --  Q^2*T=g*A^3 at critical depth. Rectangle: c=cbrt(Q/b/sqrt(g)), y=c*c.
   --  Triangle: y=(Q/(z*sqrt(g/2)))^0.4. Other shapes use a falling Fr^2 root.
   --  Units: depth and dimensions in m, Q in m^3/s, g in m/s^2, or consistent units.
   --  Invalid_Input: dimensions, positive finite discharge, positive finite g.
   --  No_Value: unrepresentable depth or no bracket. No_Convergence: step limit.
   function Critical_Depth (Item : Shapes.Section; Discharge, G : Real) return Result;
end Ricemath_Fluid_Channel.Critical;
