--  SPARK_Mode is Off: weir functions use floating-point arithmetic.
package body Ricemath_Fluid_Channel.Weir with SPARK_Mode => Off is
   use Flow;
   Pi_Name : constant String := "angle";
   --  Check up to four inputs in order; Minimum as in Flow.Check.
   function Check_All (Names : String; A, B, C, D : Real;
                       Minima : String) return Result is
      pragma Unreferenced (Names);
      R : Result;
   begin
      R := Check ("width", A, Natural'Value (Minima (Minima'First .. Minima'First)));
      return R;
   end Check_All;
   pragma Unreferenced (Check_All);
   function Check_Angle (Angle : Real) return Result is
     (if not Math.Is_Finite (Angle) then
         (False, Invalid_Input_Error (Pi_Name, "must be finite"))
      elsif Angle <= 0.0 or else Angle >= Math.Pi then
         (False, Invalid_Input_Error
            (Pi_Name, "must be greater than 0 and less than pi"))
      else (True, 0.0));
   --  The common tail: second input (minimum M), cd and g.
   function Check_Tail (Name : String; X : Real; M : Natural; Cd, G : Real)
     return Result is
      R : Result := Check (Name, X, M);
   begin
      if R.Success then R := Check ("cd", Cd); end if;
      if R.Success then R := Check ("g", G); end if;
      return R;
   end Check_Tail;
   function Rectangular_Weir_Discharge (Width, Head, Cd, G : Real) return Result is
      R : Result := Check ("width", Width);
   begin
      if R.Success then R := Check_Tail ("head", Head, 1, Cd, G); end if;
      if not R.Success then return R; end if;
      return Value_Of (2.0 / 3.0 * Cd * Width * Math.Sqrt (G + G)
                       * (Head * Math.Sqrt (Head)));
   end Rectangular_Weir_Discharge;
   function V_Notch_Weir_Discharge (Angle, Head, Cd, G : Real) return Result is
      R : Result := Check_Angle (Angle);
   begin
      if R.Success then R := Check_Tail ("head", Head, 1, Cd, G); end if;
      if not R.Success then return R; end if;
      return Value_Of (8.0 / 15.0 * Cd * Math.Tan (Angle * 0.5) * Math.Sqrt (G + G)
                       * (Head * Head * Math.Sqrt (Head)));
   end V_Notch_Weir_Discharge;
   function Broad_Crested_Weir_Discharge (Width, Head, Cd, G : Real) return Result is
      R : Result := Check ("width", Width);
      W : Real;
   begin
      if R.Success then R := Check_Tail ("head", Head, 1, Cd, G); end if;
      if not R.Success then return R; end if;
      W := Head * 2.0 / 3.0;
      return Value_Of (Cd * Width * Math.Sqrt (G) * (W * Math.Sqrt (W)));
   end Broad_Crested_Weir_Discharge;
   function Rectangular_Weir_Head (Width, Discharge, Cd, G : Real) return Result is
      R : Result := Check ("width", Width);
      U, C : Real;
   begin
      if R.Success then R := Check_Tail ("discharge", Discharge, 1, Cd, G); end if;
      if not R.Success then return R; end if;
      U := Discharge * 3.0 / (Cd * 2.0 * Width * Math.Sqrt (G + G));
      C := Math.Cbrt (U);
      return Value_Of (C * C);
   end Rectangular_Weir_Head;
   function Check_Trapezoid (Width, Side_Slope, X : Real; Name : String; Cd, G : Real)
     return Result is
      R : Result := Check ("width", Width);
   begin
      if R.Success then R := Check ("side_slope", Side_Slope, 1); end if;
      if R.Success then R := Check_Tail (Name, X, 1, Cd, G); end if;
      return R;
   end Check_Trapezoid;
   function Trapezoidal_Weir_Discharge (Width, Side_Slope, Head, Cd, G : Real)
     return Result is
      R : constant Result := Check_Trapezoid (Width, Side_Slope, Head, "head", Cd, G);
   begin
      if not R.Success then return R; end if;
      return Value_Of (Cd * Math.Sqrt (G + G) * (Head * Math.Sqrt (Head))
        * (2.0 / 3.0 * Width + 8.0 / 15.0 * Side_Slope * Head));
   end Trapezoidal_Weir_Discharge;
   function Trapezoidal_Weir_Head (Width, Side_Slope, Discharge, Cd, G : Real)
     return Result is
      R : Result := Check_Trapezoid (Width, Side_Slope, Discharge, "discharge", Cd, G);
      H0 : Real;
      function F (H : Real) return Solver.Result is
         D : constant Result := Trapezoidal_Weir_Discharge (Width, Side_Slope, H, Cd, G);
      begin
         return (if D.Success then (True, D.Value) else (False, D.Fault));
      end F;
      S : Solver.Result;
   begin
      if not R.Success then return R; end if;
      if Discharge = 0.0 then return (True, 0.0); end if;
      R := Rectangular_Weir_Head (Width, Discharge, Cd, G);
      if not R.Success then return R; end if;
      H0 := R.Value * (1.0 + 4.0 * Math.Epsilon);
      S := Solver.Solve_Monotone (F'Access, H0 * 0.5, H0, Solver.Down, Discharge);
      return (if S.Success then (True, S.Value) else (False, S.Fault));
   end Trapezoidal_Weir_Head;
   function V_Notch_Weir_Head (Angle, Discharge, Cd, G : Real) return Result is
      R : Result := Check_Angle (Angle);
   begin
      if R.Success then R := Check_Tail ("discharge", Discharge, 1, Cd, G); end if;
      if not R.Success then return R; end if;
      return Value_Of (Math.Powf (15.0 * Discharge
        / (8.0 * Cd * Math.Tan (Angle * 0.5) * Math.Sqrt (G + G)), 0.4));
   end V_Notch_Weir_Head;
end Ricemath_Fluid_Channel.Weir;
