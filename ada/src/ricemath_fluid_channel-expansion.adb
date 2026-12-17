with Ricemath_Fluid_Channel.Floats;
package body Ricemath_Fluid_Channel.Expansion with SPARK_Mode => Off is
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
   function Check_Conveyance (C : Compound; Depth, N_Main, N_Plain, K : Real) return Result is
      R : Result := Check_Compound (C, Depth);
   begin
      Also (R, "depth", Depth);
      Also (R, "n_main", N_Main);
      Also (R, "n_plain", N_Plain);
      Also (R, "k", K);
      return R;
   end Check_Conveyance;
   function Check_Parabola (C, Depth : Real) return Result is
     (declare R : constant Result := Check ("c", C);
      begin (if R.Success then Check ("depth", Depth, 1) else R));
   function Ratio (Area, Perimeter : Result) return Result is
     (if not Area.Success then Area elsif not Perimeter.Success then Perimeter
      else Value_Of (Area.Value / Perimeter.Value));
   function Manning_Part (K, N, Area, Perimeter : Real) return Real is
     (if Area > 0.0 then K / N * Area * Math.Powf (Area / Perimeter, Two_Thirds) else 0.0);
   function Arc (C, Depth : Real) return Real is
     (declare
         Span : constant Real := C * Math.Sqrt (Depth);
         K : constant Real := 2.0 / (C * C);
         U : constant Real := K * Span;
      begin Span * Math.Sqrt (1.0 + U * U) + Real (Wide.Math.Arcsinh (Long_Float (U))) / K);
   function Scm (P : Parts; N_Main, N_Plain, K : Real) return Real is
     (declare
         Perimeter : constant Real := P.Main_Perimeter + P.Plain_Perimeter;
         N : constant Real := Math.Powf
           ((P.Main_Perimeter * Math.Powf (N_Main, 1.5)
             + P.Plain_Perimeter * Math.Powf (N_Plain, 1.5)) / Perimeter, Two_Thirds);
      begin Manning_Part (K, N, P.Main_Area + P.Plain_Area, Perimeter));

   function Parabola_Area (C, Depth : Real) return Result is
     (declare R : constant Result := Check_Parabola (C, Depth);
      begin (if not R.Success then R else Value_Of
                (Real (Long_Float (4.0) / 3.0) * C * Depth * Math.Sqrt (Depth))));
   function Parabola_Top_Width (C, Depth : Real) return Result is
     (declare R : constant Result := Check_Parabola (C, Depth);
      begin (if not R.Success then R else Value_Of (2.0 * C * Math.Sqrt (Depth))));
   function Parabola_Wetted_Perimeter (C, Depth : Real) return Result is
     (declare R : constant Result := Check_Parabola (C, Depth);
      begin (if not R.Success then R else Value_Of (Arc (C, Depth))));
   function Parabola_Hydraulic_Radius (C, Depth : Real) return Result is
     (declare R : constant Result := Check ("depth", Depth);
      begin (if not R.Success then R else Ratio
                (Parabola_Area (C, Depth), Parabola_Wetted_Perimeter (C, Depth))));
   function Compound_Flow_Area (C : Compound; Depth : Real) return Result is
     (declare R : constant Result := Check_Compound (C, Depth);
      begin (if not R.Success then R else Value_Of
                (Split (C, Depth).Main_Area + Split (C, Depth).Plain_Area)));
   function Compound_Wetted_Perimeter (C : Compound; Depth : Real) return Result is
     (declare R : constant Result := Check_Compound (C, Depth);
      begin (if not R.Success then R else Value_Of
                (Split (C, Depth).Main_Perimeter + Split (C, Depth).Plain_Perimeter)));
   function Compound_Top_Width (C : Compound; Depth : Real) return Result is
     (declare R : constant Result := Check_Compound (C, Depth);
      begin (if not R.Success then R else Value_Of (Split (C, Depth).Top)));
   function Compound_Hydraulic_Radius (C : Compound; Depth : Real) return Result is
     (declare R : constant Result := Check ("depth", Depth);
      begin (if not R.Success then R else Ratio
                (Compound_Flow_Area (C, Depth), Compound_Wetted_Perimeter (C, Depth))));
   function Compound_Conveyance_Dcm (C : Compound; Depth, N_Main, N_Plain, K : Real) return Result is
     (declare R : constant Result := Check_Conveyance (C, Depth, N_Main, N_Plain, K);
      begin (if not R.Success then R else Value_Of
                (Manning_Part (K, N_Main, Split (C, Depth).Main_Area, Split (C, Depth).Main_Perimeter)
                 + Manning_Part
                   (K, N_Plain, Split (C, Depth).Plain_Area, Split (C, Depth).Plain_Perimeter))));
   function Compound_Conveyance_Scm (C : Compound; Depth, N_Main, N_Plain, K : Real) return Result is
     (declare R : constant Result := Check_Conveyance (C, Depth, N_Main, N_Plain, K);
      begin (if not R.Success then R else Value_Of (Scm (Split (C, Depth), N_Main, N_Plain, K))));
   --  Keep an earlier failure; otherwise check the grain and fluid inputs.
   function Grains (Earlier : Result; Rho_S, Rho, D, G : Real) return Result is
      R : Result := Earlier;
   begin
      if R.Success then R := Check ("sediment_density", Rho_S); end if;
      if R.Success then R := Check ("water_density", Rho); end if;
      if R.Success and then Rho_S <= Rho then
         R := (False, Invalid_Input_Error
           ("sediment_density", "must be greater than the water density"));
      end if;
      if R.Success then R := Check ("grain_diameter", D); end if;
      if R.Success then R := Check ("g", G); end if;
      return R;
   end Grains;
   function Moving (Tau, Theta_C, Rho_S, Rho, D, G : Real) return Result is
      R : Result := Check ("shear_stress", Tau, 1);
   begin
      if R.Success then R := Check ("critical_shields", Theta_C, 1); end if;
      return Grains (R, Rho_S, Rho, D, G);
   end Moving;
   function Theta (Tau, Rho_S, Rho, D, G : Real) return Real is (Tau / (Rho_S - Rho) / G / D);
   function Rate (Phi, Rho_S, Rho, D, G : Real) return Result is
     (Value_Of (Phi * D * Math.Sqrt ((Rho_S - Rho) / Rho * G * D)));

   --  Einstein-Brown: 40 F theta^3, with Rubey's F free of the difference of two near-equal roots.
   function Brown (T, Rho_S, Rho, D, G, Viscosity : Real) return Real is
     (declare
         Nu_D : constant Real := Viscosity / D;
         A : constant Real := 36.0 * Nu_D * Nu_D / (G * D * ((Rho_S - Rho) / Rho));
         K : constant Real := 2.0 / 3.0;
      begin 40.0 * (K / (Math.Sqrt (K + A) + Math.Sqrt (A))) * T * T * T);

   function Shields_Parameter (Tau, Rho_S, Rho, D, G : Real) return Result is
     (declare R : constant Result := Grains (Check ("shear_stress", Tau, 1), Rho_S, Rho, D, G);
      begin (if not R.Success then R else Value_Of (Theta (Tau, Rho_S, Rho, D, G))));
   function Critical_Shear_Stress (Theta_C, Rho_S, Rho, D, G : Real) return Result is
     (declare R : constant Result := Grains (Check ("critical_shields", Theta_C, 1), Rho_S, Rho, D, G);
      begin (if not R.Success then R else Value_Of (Theta_C * (Rho_S - Rho) * G * D)));
   function Bedload_Mpm (Tau, Theta_C, Rho_S, Rho, D, G : Real) return Result is
     (declare
         R : constant Result := Moving (Tau, Theta_C, Rho_S, Rho, D, G);
      begin (if not R.Success then R
             elsif not (Theta (Tau, Rho_S, Rho, D, G) > Theta_C) then (True, 0.0)
             else Rate (8.0 * Math.Powf (Theta (Tau, Rho_S, Rho, D, G) - Theta_C, 1.5),
                        Rho_S, Rho, D, G)));
   function Bedload_Eb (Tau, Theta_C, Rho_S, Rho, D, G, Viscosity : Real) return Result is
     (declare
         V : constant Result := Check ("viscosity", Viscosity);
      begin (if not V.Success then V
             elsif not Moving (Tau, Theta_C, Rho_S, Rho, D, G).Success
             then Moving (Tau, Theta_C, Rho_S, Rho, D, G)
             elsif not (Theta (Tau, Rho_S, Rho, D, G) > Theta_C) then (True, 0.0)
             else Rate (Brown (Theta (Tau, Rho_S, Rho, D, G), Rho_S, Rho, D, G, Viscosity),
                        Rho_S, Rho, D, G)));
end Ricemath_Fluid_Channel.Expansion;
