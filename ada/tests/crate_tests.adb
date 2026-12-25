with Ada.Characters.Handling;
with Ada.Directories;
with Ada.Text_IO;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Ricemath_Fluid_Channel.Types;
package body Crate_Tests is
   package body Fixture_Support is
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
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            Line_Number := Line_Number + 1;
            declare
               Text : constant String := Ada.Text_IO.Get_Line (File);
               Fields : constant Texts.Vector := Split (Text);
            begin
               if Text'Length = 0 or else Text (Text'First) /= '#' then
                  if Data.Columns.Is_Empty then
                     Data.Columns := Fields;
                  elsif Natural (Fields.Length) /= Natural (Data.Columns.Length) then
                     raise Fixture_Error with Path & ":" & Image (Line_Number) & ": wrong field count";
                  else
                     Data.Rows.Append (Row'(Fields, Line_Number));
                  end if;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         if Data.Columns.Is_Empty then raise Fixture_Error with Path & ": missing header"; end if;
         return Data;
      exception
         when others =>
            if Ada.Text_IO.Is_Open (File) then Ada.Text_IO.Close (File); end if;
            raise;
      end Read;
      function Field (Data : Table; Item : Row; Name : String) return String is
        (Item.Fields (Positive (Data.Columns.Find_Index (Name))));
      function Number (Text : String) return Long_Float is
         Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      begin
         return (if Lower = "nan" then Wide.Nan
                 elsif Lower = "inf" or Lower = "+inf" then Wide.Infinity
                 elsif Lower = "-inf" then -Wide.Infinity
                 else Long_Float'Value (Text));
      exception
         when Constraint_Error =>
            raise Fixture_Error with "bad number: " & Text;
      end Number;
      function Matches (Want : String; Got : Result) return Boolean is
        (not Got.Success and then
         (case Got.Fault.Kind is
            when Invalid_Input => Want = "InvalidInput:" & Image (Got.Fault.Name),
            when Out_Of_Range => Want = "OutOfRange:" & Image (Got.Fault.Name),
            when No_Value => Want = "NoValue",
            when No_Convergence => False));
      type Previous is record
         Item : Row;
         Y, Bound : Long_Float;
      end record;
      package History is new Ada.Containers.Vectors (Positive, Previous);
      subtype Replay_State is History.Vector;
      procedure Check (OK : Boolean; Why : String) is
      begin
         if not OK then raise Fixture_Error with Why; end if;
      end Check;
      procedure Value_Row
        (Data : Table; Item : Row; Y : Long_Float; State : in out Replay_State) is
         Last : History.Vector renames State;
         function F (Name : String) return String is (Field (Data, Item, Name));
         function N (Name : String) return Long_Float is (Number (F (Name)));
         O : constant Long_Float := N ("o");
         Unit : constant Long_Float := Long_Float (Floats.Epsilon) * N ("scale");
         Bound : constant Long_Float := N ("k") * Unit;
         At_Line : constant String := "line " & Image (Item.Line);
      begin
         Check (abs (Y - O) <= Bound, At_Line & ": route O");
         if F ("x") /= "-" then
            Check (abs (Y - N ("x")) <= Bound + abs (N ("x") - O), At_Line & ": route X");
         end if;
         if F ("mono") /= "up" and F ("mono") /= "down" then return; end if;
         for I in Last.First_Index .. Last.Last_Index loop
            if Field (Data, Last (I).Item, "variant") = F ("variant") and then
              (for all J in 2 .. 8 =>
                 Field (Data, Last (I).Item, "a" & Image (J)) = F ("a" & Image (J)))
            then
               Check ((if F ("mono") = "up" then Last (I).Y - Y else Y - Last (I).Y)
                      <= 2.0 * Long_Float'Max (Bound, Last (I).Bound), At_Line & ": route P");
               Last.Replace_Element (I, Previous'(Item, Y, Bound));
               return;
            end if;
         end loop;
         Last.Append (Previous'(Item, Y, Bound));
      end Value_Row;
      function Replay
        (Data : Table; Name : String; Evaluate : not null access function
           (Variant : String; Args : Arguments) return Result) return Natural
      is
         Counted : Natural := 0;
         State : Replay_State;
         procedure Replay_Row (Item : Row) is
            Args : Arguments (1 .. 8);
            Count : Natural := 0;
            Want : constant String := Field (Data, Item, "error");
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
               Got : constant Result := Evaluate (Field (Data, Item, "variant"), Args (1 .. Count));
            begin
               if Want /= "-" then
                  Check (Matches (Want, Got), "line " & Image (Item.Line) & ": error kind");
               elsif Got.Success then
                  Value_Row (Data, Item, Long_Float (Got.Value), State);
               else
                  Check (False, "line " & Image (Item.Line) & ": expected value");
               end if;
            end;
         exception
            when E : Fixture_Error | Constraint_Error =>
               raise Fixture_Error with "line " & Image (Item.Line) & ": "
                 & Ada.Exceptions.Exception_Message (E);
         end Replay_Row;
      begin
         for Item of Data.Rows loop
            if Field (Data, Item, "function") = Name then
               Counted := Counted + 1;
               Replay_Row (Item);
            end if;
         end loop;
         Check (Counted > 0, "no rows of " & Name);
         return Counted;
      end Replay;
   end Fixture_Support;
   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ricemath_Fluid_Channel;
   package Float_Types is new Ricemath_Fluid_Channel.Types (Float);
   package Long_Types is new Ricemath_Fluid_Channel.Types (Long_Float);
   package Fixtures is new Fixture_Support (Long_Float);
   --  Given malformed TSV, when parsed, then the error names its line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
   begin
      Assert (Fixtures.Floats.Is_Nan (Fixtures.Number ("nan")), "NaN field");
      Assert (not Fixtures.Floats.Is_Finite (Fixtures.Number ("inf")), "infinity field");
      Assert (Fixtures.Number ("-inf") < 0.0, "negative infinity");
      --  A clean build in another folder has no target/ada yet.
      Ada.Directories.Create_Path ("target/ada");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, ASCII.HT & "");
      Ada.Text_IO.Put_Line (File, "only-one");
      Ada.Text_IO.Close (File);
      begin
         declare
            Data : constant Fixtures.Table := Fixtures.Read ("target/ada/bad.tsv");
            pragma Unreferenced (Data);
         begin
            Assert (False, "bad row accepted");
         end;
      exception
         when E : Fixtures.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (E), ":4:") > 0,
                    "line number in error");
      end;
   end Test_Bad_Row;
   --  Given both precisions, when helpers and fixtures run, then bounds apply.
   generic
      type Real is digits <>;
      Path : String;
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F is new Fixture_Support (Real);
      package M renames F.Floats;
      Data : F.Table := F.Read (Path);
      Selected : F.Row_Lists.Vector;
      Cursor : Positive := 1;
      Wrong : Boolean := False;
      Count : Natural;
      function Echo (Variant : String; Args : F.Arguments) return F.Result is
         pragma Unreferenced (Variant, Args);
         Item : constant F.Row := Data.Rows (Cursor);
         Want : constant String := F.Field (Data, Item, "error");
      begin
         Cursor := Cursor + 1;
         return (if Wrong then (True, M.Nan)
           elsif Want = "-" then (True, Real (F.Number (F.Field (Data, Item, "o"))))
           elsif Want = "NoValue" then (False, No_Value_Error ("test"))
           elsif Want (Want'First .. Want'First + 12) = "InvalidInput:" then
             (False, Invalid_Input_Error (Want (Want'First + 13 .. Want'Last), "test"))
           else (False, Out_Of_Range_Error (Want (Want'First + 11 .. Want'Last), "test")));
      end Echo;
      procedure Near (Got, Want : Real) is
      begin
         Assert (abs (Got - Want) <= 16.0 * M.Epsilon * abs Want, "math helper");
      end Near;
   begin
      Near (M.Sqrt (9.0), 3.0);
      Near (M.Cbrt (8.0), 2.0);
      Near (M.Cbrt (-27.0), -3.0);
      Near (M.Powf (2.0, 3.0), 8.0);
      Near (M.Asin (0.0) + M.Tan (0.0), 0.0);
      Near (M.Hypot (3.0, 4.0), 5.0);
      Near (M.Cbrt (Real'Last / 8.0) ** 3, Real'Last / 8.0);
      Assert (M.Abs_Value (-2.0) = 2.0 and M.Min (1.0, 2.0) = 1.0
              and M.Max (3.0, 2.0) = 3.0 and M.From_F64 (0.5) = 0.5
              and M.To_F64 (0.5) = 0.5 and not M.Is_Finite (M.Infinity)
              and M.Is_Nan (M.Nan), "basic helpers");
      Assert (Natural (Data.Rows.Length) = 2342 and Data.Columns (17) = "mono", "Go counts");
      for Item of Data.Rows loop
         if F.Field (Data, Item, "function") = "flow_area" then Selected.Append (Item); end if;
      end loop;
      Data.Rows := Selected;
      Count := F.Replay (Data, "flow_area", Echo'Access);
      Assert (Count = Natural (Data.Rows.Length), "all rows replayed");
      Wrong := True;
      Cursor := 1;
      begin
         Count := F.Replay (Data, "flow_area", Echo'Access);
         Assert (False, "NaN accepted");
      exception
         when F.Fixture_Error => null;
      end;
   end Test_Replay;
   procedure Replay_32 is new Test_Replay (Float, "tests/fixtures/values_f32.tsv");
   procedure Replay_64 is new Test_Replay (Long_Float, "tests/fixtures/values.tsv");
   --  The text of the first line "version = "x"" of Cargo.toml.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
      Key  : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Key'Length
              and then Line (Line'First .. Line'First + Key'Length - 1) = Key
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + Key'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid_Input_Error ("depth", "x")) = "invalid input depth: x",
         "invalid input");
      Assert
        (Message (Out_Of_Range_Error ("slope", "y")) = "out of range slope: y",
         "out of range");
      Assert (Message (No_Value_Error ("z")) = "no value: z", "no value");
      Assert
        (Message (No_Convergence_Error ("w")) = "no convergence: w",
         "no convergence");
      Assert
        (Message (Batch_Error'(Input => To_Text ("q"), Expected => 3,
                               Actual => 2))
         = "q length is 2, expected 3",
         "batch error");
   end Test_Error_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Float_Types.Manning_Max_Ratio = Float (0.938_181_216_160_607_1),
              "Manning ratio, Float");
      Assert (Long_Types.Manning_Max_Ratio = 0.938_181_216_160_607_1,
              "Manning ratio, Long_Float");
      Assert (Float_Types.Chezy_Max_Ratio = Float (0.949_713_845_237_237_9),
              "Chezy ratio, Float");
      Assert (Long_Types.Chezy_Max_Ratio = 0.949_713_845_237_237_9,
              "Chezy ratio, Long_Float");
      Assert (G_Series'Length = 12 and F_Series'Length = 13, "series lengths");
      Assert (Long_Types.G_Coef (1) = 6.666_666_666_666_666e-1
              and Long_Types.G_Coef (12) = -1.081_618_774_623_797_4e-18,
              "G series ends, Long_Float");
      Assert (Float_Types.F_Coef (13) = Float (6.468_391_840_632_451e-19),
              "F series end, Float");
      Assert (Profile'Pos (Profile'Last) = 11, "twelve profiles");
   end Test_Constants;

   package Section_Tests is
      procedure Replay_32 (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Replay_64 (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Section_Tests;
   package body Section_Tests is separate;

   package Energy_Tests is
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Energy_Tests;
   package body Energy_Tests is separate;

   package Critical_Tests is
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Critical_Tests;
   package body Critical_Tests is separate;

   package Gvf_Tests is
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Gvf_Tests;
   package body Gvf_Tests is separate;

   package Missing_Tests is
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Missing_Tests;
   package body Missing_Tests is separate;

   package Uniform_Weir_Tests is
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Uniform_Weir_Tests;
   package body Uniform_Weir_Tests is separate;

   overriding function Name (T : Crate_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_fluid_channel crate");
   end Name;

   overriding procedure Register_Tests (T : in out Crate_Test_Case) is
   begin
      Register_Routine (T, Gvf_Tests.Properties'Access, "GVF and step fixtures and properties");
      Register_Routine (T, Missing_Tests.Properties'Access, "normal, jump, profile class and step profile fixtures");
      Register_Routine (T, Uniform_Weir_Tests.Properties'Access, "uniform and weir fixtures and edges");
      Register_Routine (T, Energy_Tests.Properties'Access, "energy fixtures and properties");
      Register_Routine (T, Critical_Tests.Properties'Access, "critical fixtures f32/f64, balance and error order");
      Register_Routine (T, Section_Tests.Replay_32'Access, "section fixture replay f32");
      Register_Routine (T, Section_Tests.Replay_64'Access, "section fixture replay f64");
      Register_Routine (T, Section_Tests.Properties'Access, "section properties, validation and overflow");
      Register_Routine (T, Replay_32'Access, "Float helpers and replay");
      Register_Routine (T, Replay_64'Access, "Long_Float helpers and replay");
      Register_Routine (T, Test_Bad_Row'Access, "bad fixture row names line");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "error texts equal Rust");
      Register_Routine (T, Test_Constants'Access, "constants, both types");
   end Register_Tests;

end Crate_Tests;
