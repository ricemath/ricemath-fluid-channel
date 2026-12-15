with Ricemath_Fluid_Channel.Critical;
with Ricemath_Fluid_Channel.Solve;
--  SPARK_Mode is Off: shared flow checks and conjugate roots use float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Fluid_Channel.Flow with SPARK_Mode => Off is
   package Critical_Flow is new Ricemath_Fluid_Channel.Critical (Real);
   package Geometry renames Critical_Flow.Geometry;
   package Shapes renames Geometry.Shapes;
   package Math renames Geometry.Math;
   package Solver is new Ricemath_Fluid_Channel.Solve (Real);
   subtype Result is Geometry.Result;
   --  Minimum 0 checks finite x; 1 also checks x>=0; 2 checks x>0.
   --  Invalid_Input names the input.
   function Check (Name : String; X : Real; Minimum : Natural := 2) return Result;
   --  Preserve a finite scalar in its own units; otherwise return No_Value.
   function Value_Of (X : Real) return Result;
   --  Validate geometry, discharge, gravity in that order; units follow geometry.
   function Get_Geometry (S : Shapes.Section; Y, Q, G : Real;
                          Positive : Boolean) return Geometry.Geometry_Result;
   --  Solve F(y)=Target across Yc. Units follow F; missing circular roots return
   --  No_Value with Reason. Callback and solver errors pass through unchanged.
   function Conjugate (S : Shapes.Section; Y, Yc, Target : Real;
      F : not null access function (X : Real) return Solver.Result;
      Reason : String) return Result;
end Ricemath_Fluid_Channel.Flow;
