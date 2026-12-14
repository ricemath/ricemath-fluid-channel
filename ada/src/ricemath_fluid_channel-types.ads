--  The generic structs and enums of src/, over a float type.
--  SPARK_Mode is Off: the unit holds float values and a generic over
--  digits <> is not proved here.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Types
  with SPARK_Mode => Off
is

   type Section_Kind is (Rectangular, Trapezoidal, Triangular, Circular);

   type Section (Kind : Section_Kind := Rectangular) is record
      case Kind is
         when Rectangular =>
            Width : Real := 1.0;
         when Trapezoidal =>
            Bottom_Width : Real := 1.0;
            Trap_Slope   : Real := 0.0;
         when Triangular =>
            Tri_Slope : Real := 1.0;
         when Circular =>
            Diameter : Real := 1.0;
      end case;
   end record;

   type Barrel_Kind is (Circular_Barrel, Box_Barrel);

   type Barrel (Kind : Barrel_Kind := Circular_Barrel) is record
      case Kind is
         when Circular_Barrel =>
            Barrel_Diameter : Real := 1.0;
         when Box_Barrel =>
            Span : Real := 1.0;
            Rise : Real := 1.0;
      end case;
   end record;

   type Culvert is record
      Shape         : Barrel;
      Length        : Real := 0.0;
      N             : Real := 0.01;
      Entrance_Loss : Real := 0.0;
   end record;

   type Reach is record
      Discharge : Real := 0.0;
      N         : Real := 0.01;
      Slope     : Real := 0.0;
      K         : Real := 1.0;
      G         : Real := 9.81;
   end record;

   --  A constant that Rust builds from an f64 is built as Real (C64).
   function Manning_Max_Ratio return Real is
     (Real (Manning_Max_Discharge_Depth_Ratio));
   function Chezy_Max_Ratio return Real is
     (Real (Chezy_Max_Discharge_Depth_Ratio));
   function G_Coef (I : Positive) return Real is (Real (G_Series (I)))
     with Pre => I <= G_Series'Last;
   function F_Coef (I : Positive) return Real is (Real (F_Series (I)))
     with Pre => I <= F_Series'Last;

end Ricemath_Fluid_Channel.Types;
