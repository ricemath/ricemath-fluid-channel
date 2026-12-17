with Ricemath_Fluid_Channel.Flow;
--  SPARK_Mode is Off: the functions use float arithmetic.
--  Port of src/sediment.rs. SI units or another consistent set.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Sediment with SPARK_Mode => Off is
   package Flow is new Ricemath_Fluid_Channel.Flow (Real);
   subtype Result is Flow.Result;
   --  theta = tau / ((rho_s - rho) g d).
   function Shields_Parameter
     (Shear_Stress, Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result;
   --  theta_c (rho_s - rho) g d.
   function Critical_Shear_Stress
     (Critical_Shields, Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result;
   --  Meyer-Peter and Mueller bed load; 0 at or below Critical_Shields.
   function Bedload_Mpm
     (Shear_Stress, Critical_Shields,
      Sediment_Density, Water_Density, Grain_Diameter, G : Real) return Result;
   --  Einstein-Brown bed load; 0 at or below Critical_Shields.
   function Bedload_Eb
     (Shear_Stress, Critical_Shields,
      Sediment_Density, Water_Density, Grain_Diameter, G : Real; Viscosity : Real) return Result;
end Ricemath_Fluid_Channel.Sediment;
