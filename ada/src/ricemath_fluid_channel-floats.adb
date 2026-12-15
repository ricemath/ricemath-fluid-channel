with Ada.Unchecked_Conversion;
with Interfaces;
with System;

package body Ricemath_Fluid_Channel.Floats is
   --  NaN and infinity are valid IEEE inputs, including validation fixtures.
   pragma Suppress (Validity_Check);
   use type Interfaces.Unsigned_64;
   use type System.Bit_Order;

   function Special (Quiet : Boolean) return Real is
      type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
      function Decode is new Ada.Unchecked_Conversion (Bytes, Real);
      Bits : Interfaces.Unsigned_64 :=
        Interfaces.Shift_Left (1, Real'Size - 1)
        - Interfaces.Shift_Left (1, Real'Machine_Mantissa - 1);
      Data : Bytes;
   begin
      if Quiet then
         Bits := Bits + Interfaces.Shift_Left (1, Real'Machine_Mantissa - 2);
      end if;
      for I in Data'Range loop
         Data (if System.Default_Bit_Order = System.Low_Order_First
               then I else Data'Last + 1 - I) :=
           Interfaces.Unsigned_8 (Interfaces.Shift_Right (Bits, 8 * (I - 1)) and 255);
      end loop;
      return Decode (Data);
   end Special;

   function Infinity return Real is (Special (False));
   function Nan return Real is (Special (True));

   function Cbrt (X : Real) return Real is
      Third_64 : constant Long_Float := 1.0 / 3.0;
      Y : Real;
   begin
      if X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      Y := Powf (abs X, Real (Third_64));
      --  Refine the exponent approximation without squaring a large root.
      for I in 1 .. 2 loop
         Y := (2.0 / 3.0) * Y + ((abs X / Y) / Y) / 3.0;
      end loop;
      return (if X < 0.0 then -Y else Y);
   end Cbrt;

   function Hypot (X, Y : Real) return Real is
      A : constant Real := Max (abs X, abs Y);
      B : constant Real := Min (abs X, abs Y);
   begin
      if abs X = Infinity or else abs Y = Infinity then
         return Infinity;
      elsif Is_Nan (X) or else Is_Nan (Y) then
         return Nan;
      elsif A = 0.0 then
         return A;
      end if;
      return A * Sqrt (1.0 + (B / A) * (B / A));
   end Hypot;
end Ricemath_Fluid_Channel.Floats;
