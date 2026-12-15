with Ricemath_Fluid_Channel.Floats;
with Ricemath_Fluid_Channel.Types;
--  Section geometry from src/section.rs. Use one length unit per call.
--  Side slopes are horizontal / vertical. Depth is measured from the invert.
--  SPARK_Mode is Off: this unit uses float arithmetic and elementary functions.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Section
  with SPARK_Mode => Off
is
   package Shapes is new Ricemath_Fluid_Channel.Types (Real);
   package Math is new Ricemath_Fluid_Channel.Floats (Real);

   type Result (Success : Boolean := True) is record
      case Success is
         when True => Value : Real := 0.0;
         when False => Fault : Error;
      end case;
   end record;

   type Geometry is record
      Area, Perimeter, Top_Width, First_Moment : Real := 0.0;
   end record;
   type Geometry_Result (Success : Boolean := True) is record
      case Success is
         when True => Value : Geometry;
         when False => Fault : Error;
      end case;
   end record;

   --  Checks dimensions in field order. Units: length; side slopes have no unit.
   --  Invalid_Input names the first nonfinite or invalid dimension. No arithmetic.
   function Check_Section (Item : Shapes.Section) return Result;

   --  Rectangle: A=b*y, P=b+2*y, T=b, M=A*y/2.
   --  Trapezoid: A=(b+z*y)*y, P=b+2*y*hypot(1,z), T=b+2*z*y,
   --  M=A*y*(3*b+2*z*y)/(6*(b+z*y)). Triangle: b=0, M=A*y/3.
   --  Circle: A=r^2*(phi-sin(phi)*cos(phi)), P=D*phi, T=2*sqrt(y*(D-y)),
   --  M=r^3*((2/3)*sin(phi)^3-cos(phi)*(phi-sin(phi)*cos(phi))).
   --  Units: A is length^2, P and T are lengths, M is length^3.
   --  Invalid_Input checks dimensions, then positive finite depth, then y<=D.
   --  Intermediate fields may be nonfinite; public scalar functions check their result.
   function Get_Geometry (Item : Shapes.Section; Depth : Real) return Geometry_Result;

   --  A=b*y, (b+z*y)*y, z*y^2, or the circular segment area. Units: length^2.
   --  Invalid_Input: bad dimensions or depth. No_Value: nonfinite result.
   function Flow_Area (Item : Shapes.Section; Depth : Real) return Result;

   --  P=b+2*y, b+2*y*hypot(1,z), 2*y*hypot(1,z), or D*phi. Units: length.
   --  Invalid_Input: bad dimensions or depth. No_Value: nonfinite result.
   function Wetted_Perimeter (Item : Shapes.Section; Depth : Real) return Result;

   --  T=b, b+2*z*y, 2*z*y, or 2*sqrt(y*(D-y)). Units: length; 0 at a full circle.
   --  Invalid_Input: bad dimensions or depth. No_Value: nonfinite result.
   function Top_Width (Item : Shapes.Section; Depth : Real) return Result;

   --  R=A/P. Units: length.
   --  Invalid_Input: bad dimensions or depth. No_Value: nonfinite result.
   function Hydraulic_Radius (Item : Shapes.Section; Depth : Real) return Result;

   --  Centroid depth below the surface is M/A. Units: length.
   --  Invalid_Input: bad dimensions or depth. No_Value: nonfinite result.
   function Centroid_Depth (Item : Shapes.Section; Depth : Real) return Result;
end Ricemath_Fluid_Channel.Section;
