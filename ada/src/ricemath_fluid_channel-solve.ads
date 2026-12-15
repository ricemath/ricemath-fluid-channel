with Ricemath_Fluid_Channel.Floats;
--  SPARK_Mode is Off: bracketing and Illinois refinement use float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Solve
  with SPARK_Mode => Off
is
   package Math is new Ricemath_Fluid_Channel.Floats (Real);
   type Result (Success : Boolean := True) is record
      case Success is
         when True => Value : Real := 0.0;
         when False => Fault : Error;
      end case;
   end record;
   type Grow is (No_Growth, Up, Down);
   --  Solve F(x)=Target with Illinois steps and a bisection safeguard.
   --  Units follow F. Errors from F pass through. No_Value means no bracket;
   --  No_Convergence means that the 200 refinement steps did not meet the bound.
   function Solve_Monotone
     (F : not null access function (X : Real) return Result;
      Low, High : Real; Growth : Grow; Target : Real) return Result;
end Ricemath_Fluid_Channel.Solve;
