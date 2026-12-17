with Ricemath_Fluid_Channel.Section;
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
   --  Fr = (Q/A)*sqrt(T/(g*A)), dimensionless. Units: consistent lengths, Q, g.
   --  Use lengths in m, discharge in m^3/s and g in m/s^2, or consistent units.
   --  Invalid_Input: dimensions, depth (finite, positive, at most a circle diameter),
   --  discharge (finite and nonnegative), g (finite and positive), in that order.
   --  No_Value: nonfinite result. A full circle or zero discharge returns zero.
   function Froude_Number
     (Item : Shapes.Section; Depth, Discharge, G : Real) return Result;
   --  Q^2*T=g*A^3 at critical depth. Rectangle: c=cbrt(Q/b/sqrt(g)), y=c*c.
   --  Triangle: y=(Q/(z*sqrt(g/2)))^0.4. Other shapes use a falling Fr^2 root.
   --  Units: consistent lengths, discharge and acceleration; returns a depth.
   --  Invalid_Input: dimensions, positive finite discharge, positive finite g.
   --  No_Value: unrepresentable depth or no bracket. No_Convergence: step limit.
   function Critical_Depth (Item : Shapes.Section; Discharge, G : Real) return Result;
end Ricemath_Fluid_Channel.Critical;
