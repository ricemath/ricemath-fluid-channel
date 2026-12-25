with Ricemath_Fluid_Channel.Section;
with Ricemath_Fluid_Channel.Uncertain;
--  Measured overloads of the section functions, in plain argument order.
--  Rectangle, trapezoid and triangle only: the circle seams are not written yet, so a
--  circular section returns No_Value. Gradients follow the input order: the section
--  dimensions in field order, then depth. Each result keeps the plain nominal bits.
--  SPARK_Mode is Off: this unit uses float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Section_Uncertain
  with SPARK_Mode => Off
is
   package Plain is new Ricemath_Fluid_Channel.Section (Real);
   package Unc is new Ricemath_Fluid_Channel.Uncertain (Real);
   subtype Measured is Unc.Measured;
   subtype Result is Unc.Result;
   subtype Correlation is Unc.Correlation;

   type Measured_Section (Kind : Plain.Shapes.Section_Kind := Plain.Shapes.Rectangular) is record
      case Kind is
         when Plain.Shapes.Rectangular => Width : Measured;
         when Plain.Shapes.Trapezoidal => Bottom_Width, Trap_Slope : Measured;
         when Plain.Shapes.Triangular => Tri_Slope : Measured;
         when Plain.Shapes.Circular => Diameter : Measured;
      end case;
   end record;

   --  Same names as Plain; the identity is the default correlation.
   function Flow_Area (Item : Measured_Section; Depth : Measured) return Result;
   function Flow_Area (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result;
   function Wetted_Perimeter (Item : Measured_Section; Depth : Measured) return Result;
   function Wetted_Perimeter (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result;
   function Top_Width (Item : Measured_Section; Depth : Measured) return Result;
   function Top_Width (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result;
   function Hydraulic_Radius (Item : Measured_Section; Depth : Measured) return Result;
   function Hydraulic_Radius (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result;
   function Centroid_Depth (Item : Measured_Section; Depth : Measured) return Result;
   function Centroid_Depth (Item : Measured_Section; Depth : Measured; Corr : Correlation)
     return Result;
end Ricemath_Fluid_Channel.Section_Uncertain;
