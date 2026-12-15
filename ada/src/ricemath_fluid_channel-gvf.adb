--  SPARK_Mode is Off: GVF uses floating-point arithmetic.
package body Ricemath_Fluid_Channel.Gvf with SPARK_Mode => Off is
   use Flow;
   function Check_Inputs (Discharge, N, Slope, K, G : Real;
                          Positive : Boolean := True) return Result is
      R : Result := Check ("discharge", Discharge, (if Positive then 2 else 1));
   begin
      if R.Success then R := Check ("n", N); end if;
      if R.Success then R := Check ("slope", Slope, 0); end if;
      if R.Success then R := Check ("k", K); end if;
      if R.Success then R := Check ("g", G); end if;
      return R;
   end Check_Inputs;
   function Friction_Slope (Item : Shapes.Section; Depth, Discharge, N, K : Real) return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R : Result;
      C, U : Real;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check ("discharge", Discharge, 1);
      if R.Success then R := Check ("n", N); end if;
      if R.Success then R := Check ("k", K); end if;
      if not R.Success then return R; end if;
      C := Math.Cbrt (Geo.Value.Area / Geo.Value.Perimeter);
      U := N * Discharge / (K * Geo.Value.Area * (C * C));
      return Value_Of (U * U);
   end Friction_Slope;
   function Gvf_Slope
     (Item : Shapes.Section; Depth, Discharge, N, Slope, K, G : Real) return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R, Sf, Fr : Result;
      Den : Real;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check_Inputs (Discharge, N, Slope, K, G, False);
      if not R.Success then return R; end if;
      Sf := Friction_Slope (Item, Depth, Discharge, N, K);
      if not Sf.Success then return Sf; end if;
      Fr := Critical_Flow.Froude_Number (Item, Depth, Discharge, G);
      if not Fr.Success then return Fr; end if;
      Den := 1.0 - Fr.Value * Fr.Value;
      if Den = 0.0 then
         return (False, No_Value_Error ("the profile slope is singular at critical flow"));
      end if;
      return Value_Of ((Slope - Sf.Value) / Den);
   end Gvf_Slope;
   function Energy (Item : Shapes.Section; Depth, Discharge, G : Real) return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      V : Real;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      V := Discharge / Geo.Value.Area;
      return (True, Depth + V * V / (G + G));
   end Energy;
   function Direct_Step_Length (Item : Shapes.Section; Discharge, N, Slope, K, G,
      Depth_Start, Depth_End : Real; Steps : Step_Count) return Result is
      R : Result := Geometry.Check_Section (Item);
      E0, E1, F0, F1 : Result;
      Y, Den, Total : Real := 0.0;
   begin
      if R.Success then R := Check_Inputs (Discharge, N, Slope, K, G); end if;
      if R.Success then R := Check ("depth_start", Depth_Start); end if;
      if R.Success then R := Check ("depth_end", Depth_End); end if;
      if not R.Success then return R; end if;
      if Steps = 0 then
         return (False, Invalid_Input_Error ("steps", "must be at least 1"));
      end if;
      E0 := Energy (Item, Depth_Start, Discharge, G);
      if not E0.Success then return E0; end if;
      F0 := Friction_Slope (Item, Depth_Start, Discharge, N, K);
      if not F0.Success then return F0; end if;
      for I in 1 .. Steps loop
         Y := (if I = Steps then Depth_End else
           Depth_Start + (Depth_End - Depth_Start) * (Real (I) / Real (Steps)));
         E1 := Energy (Item, Y, Discharge, G);
         if not E1.Success then return E1; end if;
         F1 := Friction_Slope (Item, Y, Discharge, N, K);
         if not F1.Success then return F1; end if;
         Den := Slope - (F0.Value + F1.Value) * 0.5;
         if Den = 0.0 then
            return (False, No_Value_Error ("the mean friction slope equals the bed slope"));
         end if;
         Total := Total + (E1.Value - E0.Value) / Den;
         E0 := E1; F0 := F1;
      end loop;
      return Value_Of (Total);
   end Direct_Step_Length;
end Ricemath_Fluid_Channel.Gvf;
