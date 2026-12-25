--  SPARK_Mode is Off: normal-depth functions use floating-point arithmetic.
package body Ricemath_Fluid_Channel.Normal with SPARK_Mode => Off is
   use Flow;
   use Shapes;
   --  Solve H(y)=Target on the rising branch; Peak is the depth of the largest
   --  discharge of a circle, or negative for an open section.
   function Solve_Rising
     (H : not null access function (X : Real) return Solver.Result;
      Target, Peak : Real; Is_Circle : Boolean) return Result is
      R : Solver.Result;
   begin
      if Is_Circle then
         R := H (Peak);
         if not R.Success then return (False, R.Fault); end if;
         if R.Value < Target then
            return (False, No_Value_Error
              ("the discharge is above the largest discharge of a circular section"));
         end if;
         R := Solver.Solve_Monotone (H, Peak * 0.5, Peak, Solver.Down, Target);
      else
         R := H (1.0);
         if not R.Success then return (False, R.Fault); end if;
         if R.Value < Target then
            R := Solver.Solve_Monotone (H, 1.0, 2.0, Solver.Up, Target);
         else
            R := Solver.Solve_Monotone (H, 0.5, 1.0, Solver.Down, Target);
         end if;
      end if;
      return (if R.Success then Value_Of (R.Value) else (False, R.Fault));
   end Solve_Rising;
   function Normal_Depth (Item : Shapes.Section; Discharge, N, Slope, K : Real)
     return Result is
      R : Result := Geometry.Check_Section (Item);
      function H (Y : Real) return Solver.Result is
         Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Y);
         C : Real;
      begin
         if not Geo.Success then return (False, Geo.Fault); end if;
         C := Math.Cbrt (Geo.Value.Area / Geo.Value.Perimeter);
         return (True, Geo.Value.Area * (C * C));
      end H;
   begin
      if not R.Success then return R; end if;
      R := Check ("discharge", Discharge);
      if R.Success then R := Check ("n", N); end if;
      if R.Success then R := Check ("slope", Slope); end if;
      if R.Success then R := Check ("k", K); end if;
      if not R.Success then return R; end if;
      return Solve_Rising (H'Access, Discharge * N / (K * Math.Sqrt (Slope)),
        (if Item.Kind = Circular then Manning_Max_Ratio * Item.Diameter else 0.0),
        Item.Kind = Circular);
   end Normal_Depth;
   function Chezy_Normal_Depth (Item : Shapes.Section; Discharge, C, Slope : Real)
     return Result is
      R : Result := Geometry.Check_Section (Item);
      function H (Y : Real) return Solver.Result is
         Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Y);
      begin
         if not Geo.Success then return (False, Geo.Fault); end if;
         return (True, Geo.Value.Area * Math.Sqrt (Geo.Value.Area / Geo.Value.Perimeter));
      end H;
   begin
      if not R.Success then return R; end if;
      R := Check ("discharge", Discharge);
      if R.Success then R := Check ("c", C); end if;
      if R.Success then R := Check ("slope", Slope); end if;
      if not R.Success then return R; end if;
      return Solve_Rising (H'Access, Discharge / (C * Math.Sqrt (Slope)),
        (if Item.Kind = Circular then Chezy_Max_Ratio * Item.Diameter else 0.0),
        Item.Kind = Circular);
   end Chezy_Normal_Depth;
end Ricemath_Fluid_Channel.Normal;
