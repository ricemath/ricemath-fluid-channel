with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Fluid_Channel.Critical;
with Ricemath_Fluid_Channel.Uniform;

package body Example_Report is

   package Uniform is new Ricemath_Fluid_Channel.Uniform (Long_Float);
   package Critical is new Ricemath_Fluid_Channel.Critical (Long_Float);
   package Float_Text is new Ada.Text_IO.Float_IO (Long_Float);

   function Show (X : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Float_Text.Put (Text, X, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Show;

   function Output return String is
      LF      : constant Character := Ada.Characters.Latin_1.LF;
      Channel : constant Uniform.Shapes.Section :=
        (Kind => Uniform.Shapes.Rectangular, Width => 2.0);
      Flow    : constant Uniform.Result :=
        Uniform.Manning_Discharge (Channel, 1.0, 0.013, 0.001, 1.0);
      Depth   : constant Critical.Result :=
        Critical.Critical_Depth (Channel, 5.0, 9.80665);
      Bad     : constant Uniform.Result :=
        Uniform.Manning_Discharge (Channel, -1.0, 0.013, 0.001, 1.0);
   begin
      return "flow = " & Show (Flow.Value) & " m3/s" & LF
        & "critical depth = " & Show (Depth.Value) & " m" & LF
        & (if Bad.Success then "no error" & LF
           else "error: " & Ricemath_Fluid_Channel.Message (Bad.Fault) & LF);
   end Output;

end Example_Report;
