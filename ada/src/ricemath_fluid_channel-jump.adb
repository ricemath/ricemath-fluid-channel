--  SPARK_Mode is Off: hydraulic-jump functions use floating-point arithmetic.
package body Ricemath_Fluid_Channel.Jump with SPARK_Mode => Off is
   use Gvf;
   use Gvf.Flow;
   use Shapes;
   function Specific_Force (Item : Shapes.Section; Depth, Discharge, G : Real)
     return Result is
      Geo : constant Geometry.Geometry_Result :=
        Get_Geometry (Item, Depth, Discharge, G, Positive => False);
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      return Value_Of (Discharge / Geo.Value.Area * Discharge / G + Geo.Value.First_Moment);
   end Specific_Force;
   function Sequent_Depth (Item : Shapes.Section; Depth, Discharge, G : Real)
     return Result is
      Geo : constant Geometry.Geometry_Result :=
        Get_Geometry (Item, Depth, Discharge, G, Positive => True);
      M1, Yc : Result;
      function M (Y : Real) return Solver.Result is
         R : constant Result := Specific_Force (Item, Y, Discharge, G);
      begin
         return (if R.Success then (True, R.Value) else (False, R.Fault));
      end M;
      V, F2 : Real;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      if Item.Kind = Rectangular then
         V := Discharge / Geo.Value.Area;
         F2 := V * V / (G * Depth);
         return Value_Of (Depth * (4.0 * F2) / (Math.Sqrt (1.0 + 8.0 * F2) + 1.0));
      end if;
      M1 := Specific_Force (Item, Depth, Discharge, G);
      if not M1.Success then return M1; end if;
      Yc := Critical_Flow.Critical_Depth (Item, Discharge, G);
      if not Yc.Success then return Yc; end if;
      return Conjugate (Item, Depth, Yc.Value, M1.Value, M'Access,
                        "the sequent depth exceeds the circular diameter");
   end Sequent_Depth;
   function Jump_Head_Loss (Item : Shapes.Section; Depth, Discharge, G : Real)
     return Result is
      Y2 : constant Result := Sequent_Depth (Item, Depth, Discharge, G);
      Lo, Hi, D : Real;
      E_Lo, E_Hi : Result;
   begin
      if not Y2.Success then return Y2; end if;
      Lo := Real'Min (Depth, Y2.Value);
      Hi := Real'Max (Depth, Y2.Value);
      if Item.Kind = Rectangular then
         D := Hi - Lo;
         return Value_Of (D * D * D / (4.0 * Lo * Hi));
      end if;
      E_Lo := Energy (Item, Lo, Discharge, G);
      if not E_Lo.Success then return E_Lo; end if;
      E_Hi := Energy (Item, Hi, Discharge, G);
      if not E_Hi.Success then return E_Hi; end if;
      return Value_Of (abs (E_Lo.Value - E_Hi.Value));
   end Jump_Head_Loss;
end Ricemath_Fluid_Channel.Jump;
