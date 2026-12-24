with Ricemath_Fluid_Channel.Floats;
package body Ricemath_Fluid_Channel.Uncertain with SPARK_Mode => Off is
   package Math is new Ricemath_Fluid_Channel.Floats (Real);

   function Image (Item : Note) return String is
     (case Item.Kind is
         when No_Note => "",
         when Near_Limit => "near_limit: " & Image (Item.Input));

   function Value_Of (Item : Result) return Real is
   begin
      if not Item.Success then raise Unavailable_Value; end if;
      return Item.Value;
   end Value_Of;

   function Identity (N : Positive) return Correlation is
      C : Correlation (1 .. N, 1 .. N) := [others => [others => 0.0]];
   begin
      for I in 1 .. N loop C (I, I) := 1.0; end loop;
      return C;
   end Identity;

   function Propagate
     (Nominal : Real; Item : Inputs; Gradient : Gradient_Array; Corr : Correlation;
      Lower : Gradient_Array; Open : Gradient_Array; Name : Names) return Result
   is
      N : constant Natural := Item'Length;
      Var : Real := 0.0;
      Out_Note : Note;
   begin
      for I in Item'Range loop
         if not Math.Is_Finite (Item (I).Std_Dev) or else Item (I).Std_Dev < 0.0 then
            return (False, Invalid_Input_Error ("std_dev", "must be finite and at least 0"));
         end if;
      end loop;
      if Corr'Length (1) /= N or else Corr'Length (2) /= N then
         return (False, Invalid_Input_Error ("correlation", "wrong size"));
      end if;
      for I in 1 .. N loop
         if Corr (I, I) /= 1.0 then
            return (False, Invalid_Input_Error ("correlation", "diagonal must be 1"));
         end if;
         for J in 1 .. N loop
            if Corr (I, J) /= Corr (J, I) or else not (abs Corr (I, J) <= 1.0) then
               return (False, Invalid_Input_Error ("correlation", "must be symmetric, within -1 .. 1"));
            end if;
         end loop;
      end loop;
      for I in 1 .. N loop
         for J in 1 .. N loop
            Var := Var + Gradient (I) * Gradient (J) * Item (I).Std_Dev * Item (J).Std_Dev
              * Corr (I, J);
         end loop;
      end loop;
      if Var < 0.0 then Var := 0.0; end if;
      for I in 1 .. N loop
         declare
            Low : constant Real := Item (I).Value - 2.0 * Item (I).Std_Dev;
         begin
            if Out_Note.Kind = No_Note and then Item (I).Std_Dev > 0.0
              and then (if Open (I) /= 0.0 then Low <= Lower (I) else Low < Lower (I))
            then
               Out_Note := (Near_Limit, Name (I));
            end if;
         end;
      end loop;
      return (True, Nominal, Math.Sqrt (Var), N, Gradient, Out_Note);
   end Propagate;
end Ricemath_Fluid_Channel.Uncertain;
