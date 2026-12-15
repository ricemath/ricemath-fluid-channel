with Ricemath_Fluid_Channel.Solve;
--  SPARK_Mode is Off: critical flow uses float arithmetic and elementary functions.
package body Ricemath_Fluid_Channel.Critical
  with SPARK_Mode => Off
is
   use Shapes;
   package Solver is new Ricemath_Fluid_Channel.Solve (Real);
   Passed : constant Result := (True, 0.0);
   function Check (Name : String; V : Real; Positive : Boolean) return Result is
     (if not Math.Is_Finite (V) then
         (False, Invalid_Input_Error (Name, "must be finite"))
      elsif V < 0.0 then (False, Invalid_Input_Error (Name, "must be at least 0"))
      elsif Positive and then V = 0.0 then
         (False, Invalid_Input_Error (Name, "must be greater than 0"))
      else Passed);
   function Value_Of (V : Real) return Result is
     (if Math.Is_Finite (V) then (True, V)
      else (False, No_Value_Error ("the result is not a finite value of the type")));
   function Froude_Number
     (Item : Shapes.Section; Depth, Discharge, G : Real) return Result
   is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      Step : Result;
      V : Real;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      Step := Check ("discharge", Discharge, False);
      if Step.Success then Step := Check ("g", G, True); end if;
      if not Step.Success then return Step; end if;
      V := Discharge / Geo.Value.Area;
      return Value_Of (V * Math.Sqrt (Geo.Value.Top_Width / (G * Geo.Value.Area)));
   end Froude_Number;
   function Critical_Root (Item : Shapes.Section; Q, G : Real) return Result is
      function Froude_Squared (Y : Real) return Solver.Result is
         Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Y);
         V : Real;
      begin
         if not Geo.Success then return (False, Geo.Fault); end if;
         V := Q / Geo.Value.Area;
         return (True, (V * V) * (Geo.Value.Top_Width / (G * Geo.Value.Area)));
      end Froude_Squared;
      function Root (Lo, Hi : Real; Growth : Solver.Grow) return Result is
         R : constant Solver.Result :=
           Solver.Solve_Monotone (Froude_Squared'Access, Lo, Hi, Growth, 1.0);
      begin
         return (if R.Success then (True, R.Value) else (False, R.Fault));
      end Root;
      C, Y0, U : Real;
      R : Solver.Result;
      Exponent_64 : constant Long_Float := 0.4;
   begin
      case Item.Kind is
         when Rectangular =>
            C := Math.Cbrt (Q / Item.Width / Math.Sqrt (G));
            return (True, C * C);
         when Triangular =>
            U := Q / (Item.Tri_Slope * Math.Sqrt (G * 0.5));
            return (True, Math.Powf (U, Real (Exponent_64)));
         when Trapezoidal =>
            C := Math.Cbrt (Q / Item.Bottom_Width / Math.Sqrt (G));
            Y0 := C * C;
            R := Froude_Squared (Y0);
            if not R.Success then return (False, R.Fault); end if;
            return (if R.Value < 1.0 then Root (Y0 * 0.5, Y0, Solver.Down)
                    else Root (Y0, Y0 * 2.0, Solver.Up));
         when Circular =>
            Y0 := Item.Diameter * 0.5;
            R := Froude_Squared (Y0);
            if not R.Success then return (False, R.Fault); end if;
            return (if R.Value < 1.0 then Root (Y0 * 0.5, Y0, Solver.Down)
                    else Root (Y0, Item.Diameter, Solver.No_Growth));
      end case;
   end Critical_Root;
   function Critical_Depth (Item : Shapes.Section; Discharge, G : Real) return Result is
      Step : Result := Geometry.Check_Section (Item);
   begin
      if Step.Success then Step := Check ("discharge", Discharge, True); end if;
      if Step.Success then Step := Check ("g", G, True); end if;
      if not Step.Success then return Step; end if;
      Step := Critical_Root (Item, Discharge, G);
      if not Step.Success then return Step; end if;
      return (if Step.Value > 0.0 then Value_Of (Step.Value)
              else (False, No_Value_Error
                ("the critical depth is below the smallest value of the type")));
   end Critical_Depth;
end Ricemath_Fluid_Channel.Critical;
