with Ricemath_Fluid_Channel.Gvf;
--  SPARK_Mode is Off: hydraulic-jump functions use float arithmetic and a root solver.
--  Port of src/jump.rs. Use one consistent set of units per call.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Jump with SPARK_Mode => Off is
   package Gvf is new Ricemath_Fluid_Channel.Gvf (Real);
   package Shapes renames Gvf.Shapes;
   package Math renames Gvf.Math;
   subtype Result is Gvf.Result;
   --  M=Q^2/(g*A)+A*ybar, length^3. depth>0, Q>=0, g>0.
   --  Invalid_Input: geometry, Q, g in that order. No_Value: nonfinite result.
   function Specific_Force (Item : Shapes.Section; Depth, Discharge, G : Real)
     return Result;
   --  The other depth with M(y2)=M(depth); a length. depth, Q, g > 0.
   --  Invalid_Input: geometry, Q, g in that order. No_Value: no pair in a circle,
   --  no bracket, nonfinite result. No_Convergence: solver limit.
   function Sequent_Depth (Item : Shapes.Section; Depth, Discharge, G : Real)
     return Result;
   --  Jump loss |E(lower)-E(upper)|, a nonnegative length. Inputs as Sequent_Depth.
   --  Errors of Sequent_Depth pass through. No_Value: nonfinite loss.
   function Jump_Head_Loss (Item : Shapes.Section; Depth, Discharge, G : Real)
     return Result;
end Ricemath_Fluid_Channel.Jump;
