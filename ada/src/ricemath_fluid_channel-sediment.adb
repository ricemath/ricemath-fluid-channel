package body Ricemath_Fluid_Channel.Sediment with SPARK_Mode => Off is
   use Flow;
   package Math renames Flow.Math;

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

   function Shields_Parameter (Tau, Rho_S, Rho, D, G : Real) return Result is
      R : constant Result := Grains (Check ("shear_stress", Tau, 1), Rho_S, Rho, D, G);
   begin
      return (if not R.Success then R else Value_Of (Theta (Tau, Rho_S, Rho, D, G)));
   end Shields_Parameter;

   function Critical_Shear_Stress (Theta_C, Rho_S, Rho, D, G : Real) return Result is
      R : constant Result := Grains (Check ("critical_shields", Theta_C, 1), Rho_S, Rho, D, G);
   begin
      return (if not R.Success then R else Value_Of (Theta_C * (Rho_S - Rho) * G * D));
   end Critical_Shear_Stress;

   function Bedload_Mpm (Tau, Theta_C, Rho_S, Rho, D, G : Real) return Result is
      R : constant Result := Moving (Tau, Theta_C, Rho_S, Rho, D, G);
   begin
      if not R.Success then return R; end if;
      declare
         T : constant Real := Theta (Tau, Rho_S, Rho, D, G);
         Excess : constant Real := T - Theta_C;
      begin
         if not (T > Theta_C) then return (True, 0.0); end if;
         return Rate (8.0 * Excess * Math.Sqrt (Excess), Rho_S, Rho, D, G);
      end;
   end Bedload_Mpm;

   function Bedload_Eb (Tau, Theta_C, Rho_S, Rho, D, G, Viscosity : Real) return Result is
      R : Result := Check ("viscosity", Viscosity);
   begin
      if R.Success then R := Moving (Tau, Theta_C, Rho_S, Rho, D, G); end if;
      if not R.Success then return R; end if;
      declare
         T : constant Real := Theta (Tau, Rho_S, Rho, D, G);
      begin
         if not (T > Theta_C) then return (True, 0.0); end if;
         declare
            Nu_D : constant Real := Viscosity / D;
            A : constant Real := 36.0 * Nu_D * Nu_D / (G * D * ((Rho_S - Rho) / Rho));
            K : constant Real := 2.0 / 3.0;
            --  Rubey's factor, without the difference of two near-equal roots.
            Fall : constant Real := K / (Math.Sqrt (K + A) + Math.Sqrt (A));
         begin
            return Rate (40.0 * Fall * T * T * T, Rho_S, Rho, D, G);
         end;
      end;
   end Bedload_Eb;
end Ricemath_Fluid_Channel.Sediment;
