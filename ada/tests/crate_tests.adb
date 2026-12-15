with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Ricemath_Fluid_Channel.Types;

package body Crate_Tests is

   package body Fixture_Support is
      --  Fixture NaN and infinity fields are valid IEEE values.
      pragma Suppress (Validity_Check);
      use Ricemath_Fluid_Channel;
      package Wide is new Ricemath_Fluid_Channel.Floats (Long_Float);

      function Image (N : Natural) return String is
        (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Both));

      function Split (Line : String) return Texts.Vector is
         Fields : Texts.Vector;
         Start : Positive := Line'First;
      begin
         for I in Line'Range loop
            if Line (I) = ASCII.HT then
               Fields.Append (Line (Start .. I - 1));
               Start := I + 1;
            end if;
         end loop;
         Fields.Append (Line (Start .. Line'Last));
         return Fields;
      end Split;

      function Read (Path : String) return Table is
         File : Ada.Text_IO.File_Type;
         Data : Table;
         Line_Number : Natural := 0;
         Header : Boolean := False;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            Line_Number := Line_Number + 1;
            declare
               Text : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Text'Length = 0 or else Text (Text'First) /= '#' then
                  declare
                     Fields : constant Texts.Vector := Split (Text);
                  begin
                     if not Header then
                        Data.Columns := Fields;
                        Header := True;
                     elsif Natural (Fields.Length) /= Natural (Data.Columns.Length) then
                        raise Fixture_Error with Path & ":" & Image (Line_Number)
                          & ": wrong field count";
                     else
                        Data.Rows.Append (Row'(Fields, Line_Number));
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         if not Header then
            raise Fixture_Error with Path & ":" & Image (Line_Number) & ": missing header";
         end if;
         return Data;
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
         raise Fixture_Error with "missing column: " & Name;
      end Col;

      function Field (Data : Table; Item : Row; Name : String) return String is
        (Item.Fields (Col (Data, Name)));

      function Number (Text : String) return Long_Float is
         Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      begin
         if Lower = "nan" then
            return Wide.Nan;
         elsif Lower = "inf" or else Lower = "+inf" then
            return Wide.Infinity;
         elsif Lower = "-inf" then
            return -Wide.Infinity;
         end if;
         return Long_Float'Value (Text);
      exception
         when Constraint_Error =>
            raise Fixture_Error with "bad number: " & Text;
      end Number;

      function Matches (Want : String; Got : Result) return Boolean is
      begin
         if Got.Success then
            return False;
         end if;
         case Got.Fault.Kind is
            when Invalid_Input =>
               return Want = "InvalidInput:" & Image (Got.Fault.Name);
            when Out_Of_Range =>
               return Want = "OutOfRange:" & Image (Got.Fault.Name);
            when No_Value =>
               return Want = "NoValue";
            when No_Convergence =>
               return False;
         end case;
      end Matches;

      type Previous is record
         Y, Bound : Long_Float;
      end record;
      package History is new Ada.Containers.Vectors (Positive, Previous);
      type Replay_State is record
         R : Report;
         Keys : Texts.Vector;
         Last : History.Vector;
      end record;

      procedure Check (State : in out Replay_State; OK : Boolean; Why : String) is
      begin
         if not OK then
            State.R.Failures := State.R.Failures + 1;
            State.R.Messages.Append (Why);
         end if;
      end Check;

      function Group_Key (Data : Table; Item : Row) return String is
         use Ada.Strings.Unbounded;
         Key : Unbounded_String := To_Unbounded_String (Field (Data, Item, "variant"));
      begin
         for I in 2 .. 8 loop
            Append (Key, ASCII.HT & Field (Data, Item, "a" & Image (I)));
         end loop;
         return To_String (Key);
      end Group_Key;

      procedure Value_Row
        (Data : Table; Item : Row; Y : Long_Float; State : in out Replay_State)
      is
         R : Report renames State.R;
         Keys : Texts.Vector renames State.Keys;
         Last : History.Vector renames State.Last;
         At_Line : constant String := "line " & Image (Item.Line);
         function F (Name : String) return String is (Field (Data, Item, Name));
         function N (Name : String) return Long_Float is (Number (F (Name)));
         O : constant Long_Float := N ("o");
         Unit : constant Long_Float := Long_Float (Floats.Epsilon) * N ("scale");
         Bound : constant Long_Float := N ("k") * Unit;
         K : constant String := Group_Key (Data, Item);
         Index : Natural := 0;
      begin
         if Unit > 0.0 then
            R.Worst := Long_Float'Max (R.Worst, abs (Y - O) / Unit);
         end if;
         Check (State, abs (Y - O) <= Bound, At_Line & ": route O");
         if F ("x") /= "-" then
            R.X_Rows := R.X_Rows + 1;
            Check (State, abs (Y - N ("x")) <= Bound + abs (N ("x") - O),
                   At_Line & ": route X");
         end if;
         if F ("mono") /= "up" and F ("mono") /= "down" then
            return;
         end if;
         for I in Keys.First_Index .. Keys.Last_Index loop
            if Keys (I) = K then
               Index := I;
               exit;
            end if;
         end loop;
         if Index = 0 then
            Keys.Append (K);
            Last.Append (Previous'(Y, Bound));
         else
            R.Mono_Steps := R.Mono_Steps + 1;
            Check (State, (if F ("mono") = "up" then Last (Index).Y - Y
                    else Y - Last (Index).Y)
                   <= 2.0 * Long_Float'Max (Bound, Last (Index).Bound),
                   At_Line & ": route P");
            Last.Replace_Element (Index, Previous'(Y, Bound));
         end if;
      end Value_Row;

      procedure Replay_Row
        (Data : Table; Item : Row;
         Evaluate : not null access function
           (Variant : String; Args : Arguments) return Result;
         State : in out Replay_State)
      is
         R : Report renames State.R;
         Args : Arguments (1 .. 8);
         Count : Natural := 0;
      begin
         for I in 1 .. 8 loop
            declare
               Text : constant String := Field (Data, Item, "a" & Image (I));
            begin
               if Text /= "-" then
                  Count := Count + 1;
                  Args (Count) := Real (Number (Text));
               end if;
            end;
         end loop;
         declare
            Got : constant Result :=
              Evaluate (Field (Data, Item, "variant"), Args (1 .. Count));
            Want : constant String := Field (Data, Item, "error");
         begin
            if Want /= "-" then
               R.Error_Rows := R.Error_Rows + 1;
               Check (State, Matches (Want, Got), "line " & Image (Item.Line) & ": error kind");
            elsif not Got.Success then
               Check (State, False, "line " & Image (Item.Line) & ": expected value");
            else
               Value_Row (Data, Item, Long_Float (Got.Value), State);
            end if;
         end;
      exception
         when E : Fixture_Error | Constraint_Error =>
            raise Fixture_Error with "line " & Image (Item.Line) & ": "
              & Ada.Exceptions.Exception_Message (E);
      end Replay_Row;

      function Replay
        (Data : Table; Name : String; Evaluate : not null access function
           (Variant : String; Args : Arguments) return Result) return Report
      is
         State : Replay_State;
      begin
         for Item of Data.Rows loop
            if Field (Data, Item, "function") = Name then
               State.R.Rows := State.R.Rows + 1;
               Replay_Row (Data, Item, Evaluate, State);
            end if;
         end loop;
         Check (State, State.R.Rows > 0, "no rows of " & Name);
         return State.R;
      end Replay;
   end Fixture_Support;

   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ricemath_Fluid_Channel;

   package Float_Types is new Ricemath_Fluid_Channel.Types (Float);
   package Long_Types is new Ricemath_Fluid_Channel.Types (Long_Float);

   package F32 is new Ricemath_Fluid_Channel.Floats (Float);
   package F64 is new Ricemath_Fluid_Channel.Floats (Long_Float);
   package Fixtures is new Fixture_Support (Long_Float);

   --  Given each TSV, when read, then counts match Go TestFixtureTables.
   procedure Test_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check (Path : String) is
         Data : constant Fixtures.Table := Fixtures.Read (Path);
      begin
         Assert (Natural (Data.Rows.Length) = 2342, Path & " row count");
         Assert (Natural (Data.Columns.Length) = 17, Path & " columns");
         Assert (Fixtures.Col (Data, "mono") = 17, "named columns");
      end Check;
   begin
      Check ("tests/fixtures/values.tsv");
      Check ("tests/fixtures/values_f32.tsv");
   end Test_Fixtures;

   --  Given malformed TSV, when parsed, then the error names its line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "only-one");
      Ada.Text_IO.Close (File);
      begin
         declare
            Data : constant Fixtures.Table := Fixtures.Read ("target/ada/bad.tsv");
         begin
            Assert (Data.Rows.Is_Empty, "bad row must raise");
            Assert (False, "bad row accepted");
         end;
      exception
         when E : Fixtures.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), ":3:") > 0,
                    "line number in error");
      end;
   end Test_Bad_Row;

   --  Given Go helper test inputs, when evaluated, then both types agree.
   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      generic
         type Real is digits <>;
      procedure Check;
      procedure Check is
         package F is new Ricemath_Fluid_Channel.Floats (Real);
         procedure Near (Got, Want : Real) is
         begin
            Assert (abs (Got - Want) <= 16.0 * F.Epsilon * abs Want, "math helper");
         end Near;
      begin
         Near (F.Sqrt (9.0), 3.0);
         Near (F.Cbrt (8.0), 2.0);
         Near (F.Cbrt (-27.0), -3.0);
         Near (F.Cbrt (Real'Last / 8.0) ** 3, Real'Last / 8.0);
         Near (F.Cbrt (F.Min_Positive) ** 3, F.Min_Positive);
         Near (F.Hypot (F.Min_Positive, F.Min_Positive) / F.Min_Positive, F.Sqrt (2.0));
         Near (F.Powf (2.0, 3.0), 8.0);
         Near (F.Asin (0.0), 0.0)
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 11872 bytes)
