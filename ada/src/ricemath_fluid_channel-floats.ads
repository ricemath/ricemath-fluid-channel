with Ada.Numerics.Generic_Elementary_Functions;

--  SPARK_Mode is Off: elementary functions and IEEE special values are not proved.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Floats
  with SPARK_Mode => Off, Pure
is
   Zero : constant Real := 0.0;
   One  : constant Real := 1.0;
   Two  : constant Real := 2.0;
   Half : constant Real := 0.5;
   Pi_64 : constant Long_Float := 3.141_592_653_589_793;
   Pi : constant Real := Real (Pi_64);
   Epsilon : constant Real := Real'Model_Epsilon;
   Max_Value : constant Real := Real'Last;
   Min_Positive : constant Real := Real (Real'Machine_Radix) ** (Real'Model_Emin - 1);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function From_F64 (X : Long_Float) return Real is (Real (X));
   function To_F64 (X : Real) return Long_Float is (Long_Float (X));
   function Abs_Value (X : Real) return Real is (abs X);
   function Min (X, Y : Real) return Real is (if X < Y then X else Y);
   function Max (X, Y : Real) return Real is (if X > Y then X else Y);
   function Is_Nan (X : Real) return Boolean is (X /= X);
   function Is_Finite (X : Real) return Boolean is
     (X >= Real'First and then X <= Real'Last);
   function Infinity return Real;
   function Nan return Real;

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Sqrt (X : Real) return Real renames Math.Sqrt;
   function Asin (X : Real) return Real renames Math.Arcsin;
   function Tan (X : Real) return Real renames Math.Tan;
   function Powf (X, P : Real) return Real is (Math."**" (X, P));
   function Cbrt (X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
end Ricemath_Fluid_Channel.Floats;
