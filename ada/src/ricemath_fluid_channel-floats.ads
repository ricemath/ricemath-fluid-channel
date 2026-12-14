with Ada.Numerics;

--  SPARK_Mode is Off: IEEE special values and rounding are not proved.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Floats
  with SPARK_Mode => Off, Pure
is
   Zero : constant Real := 0.0;
   One : constant Real := 1.0;
   Two : constant Real := 2.0;
   Half : constant Real := 0.5;
   Pi_64 : constant Long_Float := Ada.Numerics.Pi;
   Pi : constant Real := Real (Pi_64);
   Epsilon : constant Real := Real'Model_Epsilon;
   Max : constant Real := Real'Last;
   Min_Positive : constant Real := 2.0 ** (Real'Machine_Emin - 1);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function From_F64 (Value : Long_Float) return Real is (Real (Value));
   function To_F64 (Value : Real) return Long_Float is (Long_Float (Value));
   function Absolute (Value : Real) return Real is (abs Value);
   function Minimum (Left, Right : Real) return Real is
     (if Left < Right then Left else Right);
   function Maximum (Left, Right : Real) return Real is
     (if Left > Right then Left else Right);
   function Is_Nan (Value : Real) return Boolean is (Value /= Value);
   function Is_Finite (Value : Real) return Boolean is
     (Value >= -Max and then Value <= Max);
end Ricemath_Fluid_Channel.Floats;
