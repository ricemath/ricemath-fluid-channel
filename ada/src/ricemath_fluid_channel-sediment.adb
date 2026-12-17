--  SPARK_Mode is Off: the functions use float arithmetic.
package body Ricemath_Fluid_Channel.Sediment with SPARK_Mode => Off is
   use Flow;
   package Math renames Flow.Math;

   function Check_Grains (
      Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result is
      R : Result := Check ("sediment_density", Sediment_Density);
   begin
      if R.Success then R := Check ("water_density", Water_Density); end if;
      if R.Success and then Sediment_Density <= Water_Density then
         R := (False, Invalid_Input_Error
           ("sediment_density", "must be greater than the water density"));
      end if;
      if R.Success then R := Check ("grain_diameter", Grain_Diameter); end if;
      if R.Success then R := Check ("g", G); end if;
      return R;
   end Check_Grains;

   function Theta (Tau, Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Real is
     (Tau / (Sediment_Density - Water_Density) / G / Grain_Diameter);

   function Rate (Phi, Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result is
     (Value_Of (Phi * Grain_Diameter * Math.Sqrt
        ((Sediment_Density - Water_Density) / Water_Density * G * Grain_Diameter)));

   function Check_Moving
     (Shear_Stress, Critical_Shields,
      Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result is
      R : Result := Check ("shear_stress", Shear_Stress, 1);
   begin
      if R.Success then R := Check ("critical_shields", Critical_Shields, 1); end if;
      if R.Success then
         R := Check_Grains (Sediment_Density, Water_Density, Grain_Diameter, G);
      end if;
      return R;
   end Check_Moving;

   function Shields_Parameter
     (Shear_Stress, Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result is
      R : Result := Check ("shear_stress", Shear_Stress, 1);
   begin
      if R.Success then
         R := Check_Grains (Sediment_Density, Water_Density, Grain_Diameter, G);
      end if;
      if not R.Success then return R; end if;
      return Value_Of (Theta
        (Shear_Stress, Sediment_Density, Water_Density, Grain_Diameter, G));
   end Shields_Parameter;

   function Critical_Shear_Stress
     (Critical_Shields, Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result is
      R : Result := Check ("critical_shields", Critical_Shields, 1);
   begin
      if R.Success then
         R := Check_Grains (Sediment_Density, Water_Density, Grain_Diameter, G);
      end if;
      if not R.Success then return R; end if;
      return Value_Of (Critical_Shields
        * (Sediment_Density - Water_Density) * G * Grain_Diameter);
   end Critical_Shear_Stress;

   function Bedload_Mpm
     (Shear_Stress, Critical_Shields,
      Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result is
      R : constant Result := Check_Moving (Shear_Stress, Critical_Shields,
        Sediment_Density, Water_Density, Grain_Diameter, G);
   begin
      if not R.Success then return R; end if;
      declare
         T : constant Real := Theta
           (Shear_Stress, Sediment_Density, Water_Density, Grain_Diameter, G);
         Excess : constant Real := T - Critical_Shields;
      begin
         if not (T > Critical_Shields) then return (True, 0.0); end if;
         return Rate (8.0 * Excess * Math.Sqrt (Excess),
           Sediment_Density, Water_Density, Grain_Diameter, G);
      end;
   end Bedload_Mpm;

   function Bedload_Eb
     (Shear_Stress, Critical_Shields,
      Sediment_Density, Water_Density, Grain_Diameter, G : Real; Viscosity : Real) return Result is
      R : Result := Check ("viscosity", Viscosity);
   begin
      if R.Success then
         R := Check_Moving (Shear_Stress, Critical_Shields,
           Sediment_Density, Water_Density, Grain_Diameter, G);
      end if;
      if not R.Success then return R; end if;
      declare
         T : constant Real := Theta
           (Shear_Stress, Sediment_Density, Water_Density, Grain_Diameter, G);
      begin
         if not (T > Critical_Shields) then return (True, 0.0); end if;
         declare
            Nu_D : constant Real := Viscosity / Grain_Diameter;
            A : constant Real := 36.0 * Nu_D * Nu_D / (G * Grain_Diameter
              * ((Sediment_Density - Water_Density) / Water_Density));
            Two_Thirds : constant Real := 2.0 / 3.0;
            --  Rubey's factor, without the difference of two near-equal roots.
            Fall : constant Real :=
              Two_Thirds / (Math.Sqrt (Two_Thirds + A) + Math.Sqrt (A));
         begin
            return Rate (40.0 * Fall * T * T * T,
              Sediment_Density, Water_Density, Grain_Diameter, G);
         end;
      end;
   end Bedload_Eb;
end Ricemath_Fluid_Channel.Sediment;
