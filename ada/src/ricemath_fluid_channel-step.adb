--  SPARK_Mode is Off: the standard step uses floating-point arithmetic.
package body Ricemath_Fluid_Channel.Step with SPARK_Mode => Off is
   use Gvf;
   use Gvf.Flow;
   function Standard_Step_Depth (Item : Gvf.Shapes.Section;
      Discharge, N, Slope, K, G, Depth, Dx : Real) return Result is
      R : Result := Geometry.Check_Section (Item);
      Geo : Geometry.Geometry_Result;
      Yc : Result;
      E, Sf, V, C, U : Real;
      Rhs : Real;
      Subcritical : Boolean;
      function F (Y : Real) return Solver.Result is
         Shape : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Y);
         Velocity, Root, Friction : Real;
      begin
         if not Shape.Success then return (False, Shape.Fault); end if;
         Velocity := Discharge / Shape.Value.Area;
         Root := Gvf.Math.Cbrt (Shape.Value.Area / Shape.Value.Perimeter);
         Friction := N * Discharge / (K * Shape.Value.Area * (Root * Root));
         return (True, (Y + Velocity * Velocity / (G + G)) - Dx * (Friction * Friction) * 0.5);
      end F;
      At_Critical, Root : Solver.Result;
   begin
      if R.Success then R := Check_Inputs (Discharge, N, Slope, K, G); end if;
      if not R.Success then return R; end if;
      Geo := Geometry.Get_Geometry (Item, Depth);
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check ("dx", Dx, 0);
      if not R.Success then return R; end if;
      if Dx = 0.0 then return (False, Invalid_Input_Error ("dx", "must not be zero")); end if;
      Yc := Critical_Flow.Critical_Depth (Item, Discharge, G);
      if not Yc.Success then return Yc; end if;
      Subcritical := Depth > Yc.Value;
      if Subcritical /= (Dx > 0.0) then
         return (False, Out_Of_Range_Error ("dx",
           "must be positive for subcritical flow and negative for supercritical flow"));
      end if;
      V := Discharge / Geo.Value.Area;
      C := Gvf.Math.Cbrt (Geo.Value.Area / Geo.Value.Perimeter);
      U := N * Discharge / (K * Geo.Value.Area * (C * C));
      E := Depth + V * V / (G + G); Sf := U * U;
      Rhs := E + Dx * Sf * 0.5 - Slope * Dx;
      At_Critical := F (Yc.Value);
      if not At_Critical.Success then return (False, At_Critical.Fault); end if;
      if At_Critical.Value > Rhs then
         return (False, No_Value_Error ("there is no root on the given critical-flow branch"));
      end if;
      if not Subcritical then
         Root := Solver.Solve_Monotone (F'Access, Yc.Value * 0.5, Yc.Value, Solver.Down, Rhs);
         return (if Root.Success then Value_Of (Root.Value) else (False, Root.Fault));
      end if;
      return Conjugate (Item, 0.0, Yc.Value, Rhs, F'Access,
                        "the root would exceed the circular section diameter");
   end Standard_Step_Depth;
end Ricemath_Fluid_Channel.Step;
