with Ricemath_Fluid_Channel.Expansion;
with Ricemath_Fluid_Channel.Floats;
with Ricemath_Fluid_Channel.Uncertain;
with Ricemath_Fluid_Channel.Weir;
--  Measured forms of the weir, parabola, compound-section and sediment functions, in plain
--  argument order. Each argument is a Measured (value and standard deviation); the result
--  holds the plain nominal value bit for bit, the deviation, the gradient over the inputs
--  (a compound section uses its five fields first, then the other inputs) and a note.
--  The gradient is found by central differences with one Richardson step (one-sided at the
--  edge of the domain of an input). The default correlation is the identity; an empty
--  Correlation (No_Correlation) means the identity. A note Near_Limit names an input whose
--  two-standard-deviation interval goes below 0.
--  SPARK_Mode is Off: this unit uses float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Measured_Forms
  with SPARK_Mode => Off
is
   package Unc is new Ricemath_Fluid_Channel.Uncertain (Real);
   package Math is new Ricemath_Fluid_Channel.Floats (Real);
   package Weir_Plain is new Ricemath_Fluid_Channel.Weir (Real);
   package Expansion_Plain is new Ricemath_Fluid_Channel.Expansion (Real);
   subtype Measured is Unc.Measured;
   subtype Correlation is Unc.Correlation;

   Max_Slots : constant := 9;
   type Gradient_Array is array (1 .. Max_Slots) of Real;

   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value    : Real := 0.0;
            Std_Dev  : Real := 0.0;
            Count    : Natural range 0 .. Max_Slots := 0;
            Gradient : Gradient_Array := [others => 0.0];
            Note     : Unc.Note;
         when False =>
            Fault : Error;
      end case;
   end record;

   No_Correlation : constant Correlation (1 .. 0, 1 .. 0) := [others => [others => 0.0]];

   type Measured_Compound is record
      Bottom_Width, Side_Slope, Bank_Height, Left_Width, Right_Width : Measured;
   end record;

   function Rectangular_Weir_Discharge
     (Width, Head, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function V_Notch_Weir_Discharge
     (Angle, Head, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Broad_Crested_Weir_Discharge
     (Width, Head, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Rectangular_Weir_Head
     (Width, Discharge, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Trapezoidal_Weir_Discharge
     (Width, Side_Slope, Head, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Trapezoidal_Weir_Head
     (Width, Side_Slope, Discharge, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function V_Notch_Weir_Head
     (Angle, Discharge, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Parabola_Area
     (C, Depth : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Parabola_Top_Width
     (C, Depth : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Parabola_Wetted_Perimeter
     (C, Depth : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Parabola_Hydraulic_Radius
     (C, Depth : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Shields_Parameter
     (Tau, Rho_S, Rho, D, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Critical_Shear_Stress
     (Theta_C, Rho_S, Rho, D, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Bedload_Mpm
     (Tau, Theta_C, Rho_S, Rho, D, G : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Bedload_Eb
     (Tau, Theta_C, Rho_S, Rho, D, G, Viscosity : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Compound_Flow_Area
     (Item : Measured_Compound; Depth : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Compound_Wetted_Perimeter
     (Item : Measured_Compound; Depth : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Compound_Top_Width
     (Item : Measured_Compound; Depth : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Compound_Hydraulic_Radius
     (Item : Measured_Compound; Depth : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Compound_Conveyance_Dcm
     (Item : Measured_Compound; Depth, N_Main, N_Plain, K : Measured;
      Corr : Correlation := No_Correlation) return Result;
   function Compound_Conveyance_Scm
     (Item : Measured_Compound; Depth, N_Main, N_Plain, K : Measured;
      Corr : Correlation := No_Correlation) return Result;
end Ricemath_Fluid_Channel.Measured_Forms;
