--  SPARK_Mode is Off: shared flow operations use floating-point arithmetic.
package body Ricemath_Fluid_Channel.Flow with SPARK_Mode => Off is
   use Shapes;
   function Check (Name : String; X : Real; Minimum : Natural := 2) return Result is
     (if not Math.Is_Finite (X) then
         (False, Invalid_Input_Error (Name, "must be finite"))
      elsif Minimum > 0 and then X < 0.0 then
         (False, Invalid_Input_Error (Name, "must be at least 0"))
      elsif Minimum > 1 and then X = 0.0 then
         (False, Invalid_Input_Error (Name, "must be greater than 0"))
      else (True, 0.0));
   function Value_Of (X : Real) return Result is
     (if Math.Is_Finite (X) then (True, X)
      else (False, No_Value_Error ("the result is not a finite value of the type")));
   function Get_Geometry (S : Shapes.Section; Y, Q, G : Real;
                          Positive : Boolean) return Geometry.Geometry_Result is
      Geo : constant Geometry.Geometry_Result := Geometry.Get_Geometry (S, Y);
      R : Result;
   begin
      if not Geo.Success then return Geo; end if;
      R := Check ("discharge", Q, (if Positive then 2 else 1));
      if R.Success then R := Check ("g", G); end if;
      return (if R.Success then Geo else (False, R.Fault));
   end Get_Geometry;
   function Conjugate (S : Shapes.Section; Y, Yc, Target : Real;
      F : not null access function (X : Real) return Solver.Result;
      Reason : String) return Result is
      R : Solver.Result;
   begin
      if Y > Yc then
         R := Solver.Solve_Monotone (F, Yc * 0.5, Yc, Solver.Down, Target);
      elsif S.Kind = Circular then
         R := F (S.Diameter);
         if not R.Success then return (False, R.Fault); end if;
         if R.Value < Target then return (False, No_Value_Error (Reason)); end if;
         R := Solver.Solve_Monotone (F, Yc, S.Diameter, Solver.No_Growth, Target);
      else
         R := Solver.Solve_Monotone (F, Yc, Yc * 2.0, Solver.Up, Target);
      end if;
      return (if R.Success then Value_Of (R.Value) else (False, R.Fault));
   end Conjugate;
end Ricemath_Fluid_Channel.Flow;
