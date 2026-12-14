with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixtures is
   use Ada.Strings.Unbounded;

   function Split (Line : String) return Strings.Vector is
      Result : Strings.Vector;
      Start : Positive := Line'First;
      Last : Integer := Line'Last;
      procedure Add (Field : String) is
         Normalized : constant String (1 .. Field'Length) := Field;
      begin
         Result.Append (Normalized);
      end Add;
   begin
      if Last >= Start and then Line (Last) = ASCII.CR then
         Last := Last - 1;
      end if;
      for I in Start .. Last loop
         if Line (I) = ASCII.HT then
            Add (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Add (Line (Start .. Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Result : Table;
      Line_Number : Natural := 0;
      function Location return String is
        (Path & ":" & Ada.Strings.Fixed.Trim
           (Natural'Image (Line_Number), Ada.Strings.Both) & ": ");
      use type Ada.Containers.Count_Type;
   begin
      Result.Name := To_Unbounded_String (Path);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line_Number := Line_Number + 1;
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               declare
                  Fields : constant Strings.Vector := Split (Line);
               begin
                  if Result.Columns.Is_Empty then
                     Result.Columns := Fields;
                  elsif Fields.Length /= Result.Columns.Length then
                     raise Read_Error with Location & "wrong field count";
                  else
                     Result.Rows.Append (Fields);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Read_Error with Location & "missing header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Col (Data : Table; Name : String) return Positive is
   begin
      for I in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns (I) = Name then
            return I;
         end if;
      end loop;
      raise Read_Error with To_String (Data.Name) & ": no column " & Name;
   end Col;

   function Num (Field : String) return Long_Float is
      function From_Bits is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      if Lower = "nan" then
         return From_Bits (16#7ff8_0000_0000_0000#);
      elsif Lower = "inf" or Lower = "+inf" then
         return From_Bits (16#7ff0_0000_0000_0000#);
      elsif Lower = "-inf" then
         return From_Bits (16#fff0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Read_Error with "bad number: " & Field;
   end Num;

   function Opt (Field : String) return Optional_Number is
   begin
      if Field = "-" then
         return (Present => False);
      end if;
      return (Present => True, Value => Num (Field));
   end Opt;

   package body Replay is
      type Previous is record
         Value, Bound : Long_Float;
      end record;
      package Groups is new Ada.Containers.Indefinite_Hashed_Maps
        (String, Previous, Ada.Strings.Hash, "=");

      function Error_Matches
        (Text : String; Got : Outcome) return Boolean
      is
         use Ricemath_Fluid_Channel;
      begin
         if Got.Success then
            return False;
         end if;
         case Got.Fault.Kind is
            when Invalid_Input =>
               return Text = "InvalidInput:" & Image (Got.Fault.Name);
            when Out_Of_Range =>
               return Text = "OutOfRange:" & Image (Got.Fault.Name);
            when No_Value => return Text = "NoValue";
            when No_Convergence => return False;
         end case;
      end Error_Matches;

      type State is record
         Result : Report;
         Last : Groups.Map;
         Failures : Natural := 0;
      end record;
      procedure Check (S : in out State; Pass : Boolean) is
      begin
         if not Pass then
            S.Failures := S.Failures + 1;
         end if;
      end Check;
      function Field (Data : Table; Row : Strings.Vector; Name : String) return String is
        (Row (Col (Data, Name)));

      procedure Value_Row (S : in out State; Data : Table; Row : Strings.Vector; Got : Real) is
         Y : constant Long_Float := Long_Float (Got);
         O : constant Long_Float := Num (Field (Data, Row, "o"));
         Unit : constant Long_Float :=
           Long_Float (Real'Model_Epsilon) * Num (Field (Data, Row, "scale"));
         Bound : constant Long_Float := Num (Field (Data, Row, "k")) * Unit;
         X : constant Optional_Number := Opt (Field (Data, Row, "x"));
         Mono : constant String := Field (Data, Row, "mono");
         Key : Unbounded_String := To_Unbounded_String (Field (Data, Row, "variant"));
      begin
         if Unit > 0.0 then
            S.Result.Worst := Long_Float'Max (S.Result.Worst, abs (Y - O) / Unit);
         end if;
         Check (S, abs (Y - O) <= Bound);
         if X.Present then
            S.Result.X_Rows := S.Result.X_Rows + 1;
            Check (S, abs (Y - X.Value) <= Bound + abs (X.Value - O));
         end if;
         if Mono = "up" or Mono = "down" then
            for I in 2 .. 8 loop
               Append (Key, "|" & Field (Data, Row, "a" & Character'Val (48 + I)));
            end loop;
            if S.Last.Contains (To_String (Key)) then
               declare
                  Prev : constant Previous := S.Last (To_String (Key));
                  Step : constant Long_Float :=
                    (if Mono = "up" then Prev.Value - Y else Y - Prev.Value);
               begin
                  S.Result.Mono_Steps := S.Result.Mono_Steps + 1;
                  Check (S, Step <= 2.0 * Long_Float'Max (Bound, Prev.Bound));
               end;
            end if;
            S.Last.Include (To_String (Key), (Y, Bound));
         end if;
      end Value_Row;

      procedure Visit
        (S : in out State; Data : Table; Row : Strings.Vector;
         Call : not null access function (Variant : String; Args : Arguments)
           return Outcome) is
         Args : Arguments (1 .. 8);
         Count : Natural := 0;
      begin
         for I in 1 .. 8 loop
            declare
               N : constant Optional_Number :=
                 Opt (Field (Data, Row, "a" & Character'Val (48 + I)));
            begin
               if N.Present then
                  Count := Count + 1;
                  Args (Count) := Real (N.Value);
               end if;
            end;
         end loop;
         declare
            Got : constant Outcome :=
              Call (Field (Data, Row, "variant"), Args (1 .. Count));
            Expected : constant String := Field (Data, Row, "error");
         begin
            S.Result.Rows := S.Result.Rows + 1;
            if Expected /= "-" then
               S.Result.Error_Rows := S.Result.Error_Rows + 1;
               Check (S, Error_Matches (Expected, Got));
            elsif Got.Success then
               Value_Row (S, Data, Row, Got.Value);
            else
               Check (S, False);
            end if;
         end;
      end Visit;

      function Run
        (Data : Table; Function_Name : String;
         Call : not null access function (Variant : String; Args : Arguments)
           return Outcome) return Report
      is
         S : State;
      begin
         for Row of Data.Rows loop
            if Field (Data, Row, "function") = Function_Name then
               Visit (S, Data, Row, Call);
            end if;
         end loop;
         if S.Result.Rows = 0 or S.Failures > 0 then
            raise Replay_Error with To_String (Data.Name) & " " & Function_Name
              & ": failed rows" & Natural'Image (S.Failures);
         end if;
         return S.Result;
      end Run;
   end Replay;
end Fixtures;
