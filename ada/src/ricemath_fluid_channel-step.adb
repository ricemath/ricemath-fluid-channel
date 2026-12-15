--  SPARK_Mode is Off: the standard step uses floating-point arithmetic.
package body Ricemath_Fluid_Channel.Step with SPARK_Mode => Off is
   use Gvf;
   use Gvf.Flow;
   function Standard_Step_Depth (Item : Gvf.Shapes.Section;
      Discharge, N, Slope, K, G, Depth, Dx : Real) return Result is
      R : Result := Geometry.Check_Section (Item);
      Geo : Geometry.Geometry_Result;
      Yc, E, Sf : Result;
      Rhs : Real;
      Subcritical : Boolean;
      function F (Y : Real) return Solver.Result is
         Ey : constant Result := Energy (Item, Y, Discharge, G);
         Fy : Result;
      begin
         if not Ey.Success then return (False, Ey.Fault); end if;
         Fy := Friction_Slope (Item, Y, Discharge, N, K);
         if not Fy.Success then return (False, Fy.Fault); end if;
         return (True, Ey.Value - Dx * Fy.Value * 0.5);
      end F;
      At_Critical : Solver.Result;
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
      E := Energy (Item, Depth, Discharge, G);
      if not E.Success then return E; end if;
      Sf := Friction_Slope (Item, Depth, Discharge, N, K);
      if not Sf.Success then return Sf; end if;
      Rhs := E.Value + Dx * Sf.Value * 0.5 - Slope * Dx;
      At_Critical := F (Yc.Value);
      if not At_Critical.Success then return (False, At_Critical.Fault); end if;
      if At_Critical.Value > Rhs then
         return (False, No_Value_Error ("there is no root on the given critical-flow branch"));
      end if;
      return Conjugate (Item, (if Subcritical then 0.0 else Yc.Value * 2.0),
        Yc.Value, Rhs, F'Access, "the root would exceed the circular section diameter");
   end Standard_Step_Depth;
end Ricemath_Fluid_Channel.Step;
