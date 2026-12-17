with Ricemath_Fluid_Channel.Flow;
--  Port of src/sediment.rs, SI units or another consistent set. Tau is the bed shear stress.
--  SPARK_Mode is Off: the functions use float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Sediment with SPARK_Mode => Off is
   package Flow is new Ricemath_Fluid_Channel.Flow (Real);
   subtype Result is Flow.Result;
   --  theta = tau / ((rho_s - rho) g d).
   function Shields_Parameter (Tau, Rho_S, Rho, D, G : Real) return Result;
   --  theta_c (rho_s - rho) g d.
   function Critical_Shear_Stress (Theta_C, Rho_S, Rho, D, G : Real) return Result;
   --  Meyer-Peter and Mueller, and Einstein-Brown, bed load; 0 at or below Theta_C.
   function Bedload_Mpm (Tau, Theta_C, Rho_S, Rho, D, G : Real) return Result;
   function Bedload_Eb (Tau, Theta_C, Rho_S, Rho, D, G, Viscosity : Real) return Result;
end Ricemath_Fluid_Channel.Sediment;
