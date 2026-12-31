--  SPARK_Mode is Off: classification uses floating-point arithmetic.
package body Ricemath_Fluid_Channel.Profile_Class with SPARK_Mode => Off is
   use Normal.Flow;
   function Check_Inputs (Discharge, N, Slope, K, G : Real) return Normal.Flow.Result is
      R : Normal.Flow.Result;
   begin
      R := Check ("discharge", Discharge);
      if R.Success then R := Check ("n", N); end if;
      if R.Success then R := Check ("slope", Slope, 0); end if;
      if R.Success then R := Check ("k", K); end if;
      if R.Success then R := Check ("g", G); end if;
      return R;
   end Check_Inputs;

   function Classify (Item : Shapes.Section; Depth, Discharge, N, Slope, K, G : Real)
     return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R : Normal.Flow.Result;
      Yc, Yn : Normal.Flow.Result;
      Boundary : constant Error := No_Value_Error ("depth is on a profile zone boundary");
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check_Inputs (Discharge, N, Slope, K, G);
      if not R.Success then return (False, R.Fault); end if;
      Yc := Critical_Flow.Critical_Depth (Item, Discharge, G);
      if not Yc.Success then return (False, Yc.Fault); end if;
      if Depth = Yc.Value then return (False, Boundary); end if;
      if Slope <= 0.0 then
         if Slope = 0.0 then
            return (True, (if Depth > Yc.Value then H2 else H3));
         end if;
         return (True, (if Depth > Yc.Value then A2 else A3));
      end if;
      Yn := Normal.Normal_Depth (Item, Discharge, N, Slope, K);
      if not Yn.Success then return (False, Yn.Fault); end if;
      if Depth = Yn.Value then return (False, Boundary); end if;
      if Yn.Value > Yc.Value then
         return (True, (if Depth > Yn.Value then M1 elsif Depth > Yc.Value then M2 else M3));
      elsif Yn.Value < Yc.Value then
         return (True, (if Depth > Yc.Value then S1 elsif Depth > Yn.Value then S2 else S3));
      end if;
      return (True, (if Depth > Yc.Value then C1 else C3));
   end Classify;
end Ricemath_Fluid_Channel.Profile_Class;
