with Ricemath_Fluid_Channel.Floats;
with Ricemath_Fluid_Channel.Types;
--  Culverts under outlet control, barrel flowing full (port of src/culvert.rs).
--  H = (1 + ke + 2 g n^2 L / (k^2 R^(4/3))) V^2 / (2 g), V = Q / A, R = A / P.
--  Circle: A = pi D^2 / 4, P = pi D. Box: A = span * rise, P = 2 (span + rise).
--  One set of units per call. k and g are inputs.
--  SPARK_Mode is Off: the unit has float arithmetic and a cube root.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Culvert
  with SPARK_Mode => Off
is

   package Shapes is new Ricemath_Fluid_Channel.Types (Real);
   package Math is new Ricemath_Fluid_Channel.Floats (Real);

   --  The Rust Result<T, Error>: a value or an error value.
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Real := 0.0;
         when False =>
            Fault : Error;
      end case;
   end record;

   --  H = (1 + ke + fric) V^2 / (2 g) of a full barrel; the result is a length.
   --  Units: lengths in m, discharge in m^3/s, g in m/s^2 (k = 1 in SI, 1.486 in US units).
   --  Errors: Invalid_Input for the barrel (diameter, or span then rise), length, n,
   --  entrance_loss, discharge, k, g; No_Value if the loss is not finite.
   function Culvert_Full_Flow_Loss
     (Item : Shapes.Culvert; Discharge, K, G : Real) return Result;

   --  HW = outlet_depth + H - L S above the inlet invert; it may be below 0.
   --  Units as above; slope is dimensionless, positive downhill.
   --  Errors: as the loss, then Invalid_Input for outlet_depth and slope; No_Value
   --  if the loss or the headwater is not finite.
   function Culvert_Outlet_Control_Headwater
     (Item : Shapes.Culvert; Discharge, K, G, Outlet_Depth, Slope : Real) return Result;

   --  Q = A sqrt (2 g loss / (1 + ke + fric)): the inverse of the loss; the result is
   --  a discharge in m^3/s.
   --  Errors: Invalid_Input for the barrel fields, loss, k, g; No_Value if Q is not finite.
   function Culvert_Full_Flow_Discharge
     (Item : Shapes.Culvert; Loss, K, G : Real) return Result;

   --  Q at a headwater above the inlet invert, with loss = HW - outlet_depth + L S.
   --  Errors: Invalid_Input for the barrel fields, headwater, k, g, outlet_depth, slope
   --  (in that order); No_Value for a headwater below zero flow or a Q not finite.
   function Culvert_Outlet_Control_Discharge
     (Item : Shapes.Culvert; Headwater, K, G, Outlet_Depth, Slope : Real) return Result;

end Ricemath_Fluid_Channel.Culvert;
