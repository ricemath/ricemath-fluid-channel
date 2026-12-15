--  SPARK_Mode is Off: uniform-flow functions use floating-point arithmetic.
package body Ricemath_Fluid_Channel.Uniform with SPARK_Mode => Off is
   use Flow;
   use Shapes;
   function Fail (R : Result) return Boolean is (not R.Success);
   function Manning_Discharge (Item : Shapes.Section; Depth, N, Slope, K : Real)
     return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R : Result;
      C : Real;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check ("n", N);
      if Fail (R) then return R; end if;
      R := Check ("slope", Slope, 1);
      if Fail (R) then return R; end if;
      R := Check ("k", K);
      if Fail (R) then return R; end if;
      C := Math.Cbrt (Geo.Value.Area / Geo.Value.Perimeter);
      return Value_Of (K / N * Geo.Value.Area * (C * C) * Math.Sqrt (Slope));
   end Manning_Discharge;
   function Chezy_Discharge (Item : Shapes.Section; Depth, C, Slope : Real)
     return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R : Result;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check ("c", C);
      if Fail (R) then return R; end if;
      R := Check ("slope", Slope, 1);
      if Fail (R) then return R; end if;
      return Value_Of (C * Geo.Value.Area
        * Math.Sqrt (Geo.Value.Area / Geo.Value.Perimeter * Slope));
   end Chezy_Discharge;
   function Critical_Slope (Item : Shapes.Section; Discharge, N, K, G : Real)
     return Result is
      S : constant Geometry.Result := Geometry.Check_Section (Item);
      R : Result;
      Yc : Result;
      Geo : Geometry.Geometry_Result;
      C, U : Real;
   begin
      if Fail (S) then return S; end if;
      R := Check ("discharge", Discharge);
      if Fail (R) then return R; end if;
      R := Check ("n", N);
      if Fail (R) then return R; end if;
      R := Check ("k", K);
      if Fail (R) then return R; end if;
      R := Check ("g", G);
      if Fail (R) then return R; end if;
      Yc := Critical_Flow.Critical_Depth (Item, Discharge, G);
      if Fail (Yc) then return Yc; end if;
      Geo := Geometry.Get_Geometry (Item, Yc.Value);
      if not Geo.Success then return (False, Geo.Fault); end if;
      C := Math.Cbrt (Geo.Value.Area / Geo.Value.Perimeter);
      U := N * Discharge / (K * Geo.Value.Area * (C * C));
      return Value_Of (U * U);
   end Critical_Slope;
   function Manning_Roughness (Item : Shapes.Section; Depth, Discharge, Slope, K : Real)
     return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R : Result;
      C : Real;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check ("discharge", Discharge);
      if Fail (R) then return R; end if;
      R := Check ("slope", Slope);
      if Fail (R) then return R; end if;
      R := Check ("k", K);
      if Fail (R) then return R; end if;
      C := Math.Cbrt (Geo.Value.Area / Geo.Value.Perimeter);
      return Value_Of (K * Geo.Value.Area * (C * C) * Math.Sqrt (Slope) / Discharge);
   end Manning_Roughness;
   function Chezy_Coefficient (Item : Shapes.Section; Depth, Discharge, Slope : Real)
     return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R : Result;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check ("discharge", Discharge);
      if Fail (R) then return R; end if;
      R := Check ("slope", Slope);
      if Fail (R) then return R; end if;
      return Value_Of (Discharge / (Geo.Value.Area
        * Math.Sqrt (Geo.Value.Area / Geo.Value.Perimeter * Slope)));
   end Chezy_Coefficient;
   function Mean_Boundary_Shear_Stress
     (Item : Shapes.Section; Depth, Slope, Density, G : Real) return Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (Item, Depth);
      R : Result;
   begin
      if not Geo.Success then return (False, Geo.Fault); end if;
      R := Check ("slope", Slope, 1);
      if Fail (R) then return R; end if;
      R := Check ("density", Density);
      if Fail (R) then return R; end if;
      R := Check ("g", G);
      if Fail (R) then return R; end if;
      return Value_Of (Density * G * (Geo.Value.Area / Geo.Value.Perimeter) * Slope);
   end Mean_Boundary_Shear_Stress;
end Ricemath_Fluid_Channel.Uniform;
