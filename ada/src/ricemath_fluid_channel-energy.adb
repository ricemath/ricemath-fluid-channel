--  SPARK_Mode is Off: energy functions use floating-point arithmetic.
package body Ricemath_Fluid_Channel.Energy with SPARK_Mode => Off is
   use Flow;
   use Shapes;
   function Specific_Energy (Item : Shapes.Section; Depth, Discharge, G : Real) return Result is
      Geo : constant Geometry.Geometry_Result := Get_Geometry (Item, Depth, Discharge, G, False);
      V : Real;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      V := Discharge / Geo.Value.Area;
      return Value_Of (Depth + V * V / (G + G));
   end Specific_Energy;
   function Alternate_Depth (Item : Shapes.Section; Depth, Discharge, G : Real) return Result is
      Geo : constant Geometry.Geometry_Result := Get_Geometry (Item, Depth, Discharge, G, True);
      Target, Yc : Result;
      V : Real;
      function F (Y : Real) return Solver.Result is
         R : constant Result := Specific_Energy (Item, Y, Discharge, G);
      begin
         return (if R.Success then (True, R.Value) else (False, R.Fault));
      end F;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      V := Discharge / Geo.Value.Area;
      Target := Value_Of (Depth + V * V / (G + G));
      if not Target.Success then return Target; end if;
      Yc := Critical_Flow.Critical_Depth (Item, Discharge, G);
      if not Yc.Success then return Yc; end if;
      return Conjugate (Item, Depth, Yc.Value, Target.Value, F'Access,
                        "the full circle has less energy than the requested depth");
   end Alternate_Depth;
   function Minimum_Specific_Energy (Item : Shapes.Section; Discharge, G : Real) return Result is
      R : constant Result := Critical_Flow.Critical_Depth (Item, Discharge, G);
   begin
      if not R.Success then return R; end if;
      return Specific_Energy (Item, R.Value, Discharge, G);
   end Minimum_Specific_Energy;
   function Energy_Discharge (Item : Shapes.Section; Depth, Energy, G : Real) return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R : Result;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check ("energy", Energy, 0);
      if not R.Success then return R; end if;
      if Energy < Depth then
         return (False, Invalid_Input_Error ("energy", "must be at least the depth"));
      end if;
      R := Check ("g", G);
      if not R.Success then return R; end if;
      return Value_Of (Geo.Value.Area * Math.Sqrt ((G + G) * (Energy - Depth)));
   end Energy_Discharge;
   function Max_Discharge_At_Energy (Item : Shapes.Section; Energy, G : Real) return Result is
      function F (Y : Real) return Solver.Result is
         Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Y);
         Half_Depth : Real := Math.Max_Value;
      begin
         if not Geo.Success then return (False, Geo.Fault); end if;
         if Geo.Value.Top_Width > 0.0 then
            Half_Depth := Geo.Value.Area / (Geo.Value.Top_Width + Geo.Value.Top_Width);
         end if;
         return (True, Y + Half_Depth);
      end F;
      R : Result := Geometry.Check_Section (Item);
      Root, At_Low : Solver.Result;
      Low : Real;
      Geo : Geometry.Geometry_Result;
   begin
      if R.Success then R := Check ("energy", Energy); end if;
      if R.Success then R := Check ("g", G); end if;
      if not R.Success then return R; end if;
      if Item.Kind = Circular then
         Low := Item.Diameter * 0.5;
         At_Low := F (Low);
         if not At_Low.Success then return (False, At_Low.Fault); end if;
         Root := (if At_Low.Value >= Energy then
           Solver.Solve_Monotone (F'Access, Low * 0.5, Low, Solver.Down, Energy)
           else Solver.Solve_Monotone (F'Access, Low, Item.Diameter, Solver.No_Growth, Energy));
      else
         Low := (Energy + Energy) / 3.0;
         At_Low := F (Low);
         if not At_Low.Success then return (False, At_Low.Fault); end if;
         Root := (if At_Low.Value > Energy then (True, Low) else
           Solver.Solve_Monotone (F'Access, Low, Energy, Solver.No_Growth, Energy));
      end if;
      if not Root.Success then return (False, Root.Fault); end if;
      Geo := Geometry.Get_Geometry (Item, Root.Value);
      if not Geo.Success then return (False, Geo.Fault); end if;
      return Value_Of (Geo.Value.Area * Math.Sqrt (G * Geo.Value.Area / Geo.Value.Top_Width));
   end Max_Discharge_At_Energy;
end Ricemath_Fluid_Channel.Energy;
