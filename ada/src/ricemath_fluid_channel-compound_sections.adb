with Ricemath_Fluid_Channel.Floats;
package body Ricemath_Fluid_Channel.Compound_Sections with SPARK_Mode => Off is
   use Flow;
   package Math renames Flow.Math;
   package Wide is new Ricemath_Fluid_Channel.Floats (Long_Float);
   Two_Thirds : constant Real := Real (Long_Float (2.0) / 3.0);

   --  Area and perimeter of the main part and of the floodplains, and the top width.
   type Parts is record
      Main_Area, Main_Perimeter, Plain_Area, Plain_Perimeter, Top : Real;
   end record;

   function Split (C : Compound; Y : Real) return Parts is
      Z : constant Real := C.Side_Slope;
      Low : constant Real := Math.Min (Y, C.Bank_Height);
      Over : constant Real := Math.Max (Y - C.Bank_Height, 0.0);
      Wide_Top : constant Real := C.Bottom_Width + 2.0 * Z * C.Bank_Height;
      function Plain (Width : Real) return Real is
        (if Over > 0.0 and Width > 0.0 then Width + Over else 0.0);
   begin
      return
        (Main_Area => (C.Bottom_Width + Z * Low) * Low + Wide_Top * Over,
         Main_Perimeter => C.Bottom_Width + 2.0 * Low * Math.Sqrt (1.0 + Z * Z),
         Plain_Area => (C.Left_Width + C.Right_Width) * Over,
         Plain_Perimeter => Plain (C.Left_Width) + Plain (C.Right_Width),
         Top => (if Over > 0.0 then Wide_Top + C.Left_Width + C.Right_Width
                 else C.Bottom_Width + 2.0 * Z * Low));
   end Split;

   --  Keep the first failure; otherwise check the next input.
   procedure Also (R : in out Result; Name : String; X : Real; Minimum : Natural := 2) is
   begin
      if R.Success then R := Check (Name, X, Minimum); end if;
   end Also;

   function Check_Compound (C : Compound; Depth : Real) return Result is
      R : Result := Check ("bottom_width", C.Bottom_Width);
   begin
      Also (R, "side_slope", C.Side_Slope, 1);
      Also (R, "bank_height", C.Bank_Height);
      Also (R, "left_width", C.Left_Width, 1);
      Also (R, "right_width", C.Right_Width, 1);
      Also (R, "depth", Depth, 1);
      return R;
   end Check_Compound;

   function Check_Parabola (C, Depth : Real) return Result is
      R : Result := Check ("c", C);
   begin
      Also (R, "depth", Depth, 1);
      return R;
   end Check_Parabola;

   function Parabola_Area (C, Depth : Real) return Result is
      R : constant Result := Check_Parabola (C, Depth);
   begin
      return (if not R.Success then R else Value_Of
                (Real (Long_Float (4.0) / 3.0) * C * Depth * Math.Sqrt (Depth)));
   end Parabola_Area;

   function Parabola_Top_Width (C, Depth : Real) return Result is
      R : constant Result := Check_Parabola (C, Depth);
   begin
      return (if not R.Success then R else Value_Of (2.0 * C * Math.Sqrt (Depth)));
   end Parabola_Top_Width;

   function Parabola_Wetted_Perimeter (C, Depth : Real) return Result is
      R : constant Result := Check_Parabola (C, Depth);
   begin
      if not R.Success then return R; end if;
      declare
         Span : constant Real := C * Math.Sqrt (Depth);
         K : constant Real := 2.0 / (C * C);
         U : constant Real := K * Span;
         A : constant Real := Real (Wide.Math.Arcsinh (Long_Float (U)));
      begin
         return Value_Of (Span * Math.Sqrt (1.0 + U * U) + A / K);
      end;
   end Parabola_Wetted_Perimeter;

   function Ratio (Area, Perimeter : Result) return Result is
     (if not Area.Success then Area elsif not Perimeter.Success then Perimeter
      else Value_Of (Area.Value / Perimeter.Value));

   function Parabola_Hydraulic_Radius (C, Depth : Real) return Result is
      R : constant Result := Check ("depth", Depth);
   begin
      return (if not R.Success then R
              else Ratio (Parabola_Area (C, Depth), Parabola_Wetted_Perimeter (C, Depth)));
   end Parabola_Hydraulic_Radius;

   function Compound_Flow_Area (C : Compound; Depth : Real) return Result is
      R : constant Result := Check_Compound (C, Depth);
   begin
      if not R.Success then return R; end if;
      return Value_Of (Split (C, Depth).Main_Area + Split (C, Depth).Plain_Area);
   end Compound_Flow_Area;

   function Compound_Wetted_Perimeter (C : Compound; Depth : Real) return Result is
      R : constant Result := Check_Compound (C, Depth);
   begin
      if not R.Success then return R; end if;
      return Value_Of (Split (C, Depth).Main_Perimeter + Split (C, Depth).Plain_Perimeter);
   end Compound_Wetted_Perimeter;

   function Compound_Top_Width (C : Compound; Depth : Real) return Result is
      R : constant Result := Check_Compound (C, Depth);
   begin
      return (if not R.Success then R else Value_Of (Split (C, Depth).Top));
   end Compound_Top_Width;

   function Compound_Hydraulic_Radius (C : Compound; Depth : Real) return Result is
      R : constant Result := Check ("depth", Depth);
   begin
      return (if not R.Success then R
              else Ratio (Compound_Flow_Area (C, Depth), Compound_Wetted_Perimeter (C, Depth)));
   end Compound_Hydraulic_Radius;

   function Manning_Part (K, N, Area, Perimeter : Real) return Real is
     (if Area > 0.0 then K / N * Area * Math.Powf (Area / Perimeter, Two_Thirds) else 0.0);

   function Check_Conveyance (C : Compound; Depth, N_Main, N_Plain, K : Real) return Result is
      R : Result := Check_Compound (C, Depth);
   begin
      Also (R, "depth", Depth);
      Also (R, "n_main", N_Main);
      Also (R, "n_plain", N_Plain);
      Also (R, "k", K);
      return R;
   end Check_Conveyance;

   function Compound_Conveyance_Dcm
     (C : Compound; Depth, N_Main, N_Plain, K : Real) return Result
   is
      R : constant Result := Check_Conveyance (C, Depth, N_Main, N_Plain, K);
   begin
      if not R.Success then return R; end if;
      declare
         P : constant Parts := Split (C, Depth);
      begin
         return Value_Of (Manning_Part (K, N_Main, P.Main_Area, P.Main_Perimeter)
                          + Manning_Part (K, N_Plain, P.Plain_Area, P.Plain_Perimeter));
      end;
   end Compound_Conveyance_Dcm;

   function Compound_Conveyance_Scm
     (C : Compound; Depth, N_Main, N_Plain, K : Real) return Result
   is
      R : constant Result := Check_Conveyance (C, Depth, N_Main, N_Plain, K);
   begin
      if not R.Success then return R; end if;
      declare
         P : constant Parts := Split (C, Depth);
         Perimeter : constant Real := P.Main_Perimeter + P.Plain_Perimeter;
         Equivalent : constant Real := Math.Powf
           ((P.Main_Perimeter * Math.Powf (N_Main, 1.5)
             + P.Plain_Perimeter * Math.Powf (N_Plain, 1.5)) / Perimeter, Two_Thirds);
      begin
         return Value_Of (Manning_Part (K, Equivalent, P.Main_Area + P.Plain_Area, Perimeter));
      end;
   end Compound_Conveyance_Scm;
end Ricemath_Fluid_Channel.Compound_Sections;
