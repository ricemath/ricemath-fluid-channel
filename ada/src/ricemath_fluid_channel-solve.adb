--  SPARK_Mode is Off: the solver uses float arithmetic and IEEE special values.
package body Ricemath_Fluid_Channel.Solve
  with SPARK_Mode => Off
is
   type Bracket is record
      Lo, Hi, F_Lo, F_Hi : Real;
   end record;
   function Missing return Result is
     ((False, No_Value_Error ("no value of the branch gives the target")));
   function Inside (A, B, Target : Real) return Boolean is
     ((A <= Target and then Target <= B) or else (B <= Target and then Target <= A));
   function Grow_Bracket
     (F : not null access function (X : Real) return Result;
      B : in out Bracket; Growth : Grow; Target : Real) return Result
   is
      R : Result := F (B.Lo);
      Steps : Natural := 0;
   begin
      if not R.Success then return R; end if;
      B.F_Lo := R.Value;
      R := F (B.Hi);
      if not R.Success then return R; end if;
      B.F_Hi := R.Value;
      while not Inside (B.F_Lo, B.F_Hi, Target) loop
         Steps := Steps + 1;
         if Growth = No_Growth or else Steps > 2200 then return Missing; end if;
         if Growth = Up then
            B.Lo := B.Hi;
            B.F_Lo := B.F_Hi;
            B.Hi := B.Hi * 2.0;
            if not Math.Is_Finite (B.Hi) then return Missing; end if;
            R := F (B.Hi);
            if not R.Success then return R; end if;
            B.F_Hi := R.Value;
         else
            B.Hi := B.Lo;
            B.F_Hi := B.F_Lo;
            B.Lo := B.Lo * 0.5;
            if B.Lo = 0.0 then return Missing; end if;
            R := F (B.Lo);
            if not R.Success then return R; end if;
            B.F_Lo := R.Value;
         end if;
      end loop;
      return (True, 0.0);
   end Grow_Bracket;
   type Residuals is record
      G_Lo, G_Hi, W_Lo, W_Hi : Real;
      Last_End : Integer range -1 .. 1 := 0;
   end record;
   function Narrow (B : Bracket) return Boolean is
     (B.Hi - B.Lo <= 2.0 * Math.Epsilon * Math.Max (abs B.Lo, abs B.Hi));
   function Nearest (B : Bracket; R : Residuals) return Result is
     ((True, (if abs R.G_Lo <= abs R.G_Hi then B.Lo else B.Hi)));
   procedure Move_End
     (B : in out Bracket; R : in out Residuals; X, GX : Real; Lo_Negative : Boolean)
   is
   begin
      if (GX < 0.0) = Lo_Negative then
         B.Lo := X;
         R.G_Lo := GX;
         R.W_Lo := GX;
         if R.Last_End = -1 then R.W_Hi := R.W_Hi * 0.5; end if;
         R.Last_End := -1;
      else
         B.Hi := X;
         R.G_Hi := GX;
         R.W_Hi := GX;
         if R.Last_End = 1 then R.W_Lo := R.W_Lo * 0.5; end if;
         R.Last_End := 1;
      end if;
   end Move_End;
   function Refine
     (F : not null access function (X : Real) return Result;
      B : in out Bracket; Target : Real) return Result
   is
      R : Residuals :=
        (B.F_Lo - Target, B.F_Hi - Target, B.F_Lo - Target, B.F_Hi - Target, 0);
      Lo_Negative : constant Boolean := R.G_Lo < 0.0;
      Width_2 : Real := B.Hi - B.Lo;
      Width_1 : Real := Width_2;
      Width, X : Real;
      FX : Result;
   begin
      for I in 1 .. 200 loop
         Width := B.Hi - B.Lo;
         exit when Narrow (B);
         X := B.Hi - R.W_Hi * (Width / (R.W_Hi - R.W_Lo));
         if not (X > B.Lo and then X < B.Hi) or else Width > 0.5 * Width_2 then
            X := B.Lo + Width * 0.5;
         end if;
         Width_2 := Width_1;
         Width_1 := Width;
         exit when X <= B.Lo or else X >= B.Hi;
         FX := F (X);
         if not FX.Success then return FX; end if;
         if FX.Value = Target then return (True, X); end if;
         Move_End (B, R, X, FX.Value - Target, Lo_Negative);
         if Narrow (B) then return Nearest (B, R); end if;
      end loop;
      if Narrow (B) or else B.Lo + (B.Hi - B.Lo) * 0.5 <= B.Lo then
         return Nearest (B, R);
      end if;
      return (False, No_Convergence_Error ("the bracketing solver reached its step limit"));
   end Refine;
   function Solve_Monotone
     (F : not null access function (X : Real) return Result;
      Low, High : Real; Growth : Grow; Target : Real) return Result
   is
      B : Bracket := (Low, High, 0.0, 0.0);
      R : constant Result := Grow_Bracket (F, B, Growth, Target);
   begin
      if not R.Success then return R; end if;
      if B.F_Lo = Target then return (True, B.Lo); end if;
      if B.F_Hi = Target then return (True, B.Hi); end if;
      return Refine (F, B, Target);
   end Solve_Monotone;
end Ricemath_Fluid_Channel.Solve;
