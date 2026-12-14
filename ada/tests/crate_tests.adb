with Ada.Containers;
with Ada.Text_IO;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixtures;
with Interfaces;
with Ada.Unchecked_Conversion;
with Ricemath_Fluid_Channel.Floats;
with AUnit.Assertions;
with Ricemath_Fluid_Channel;
with Ricemath_Fluid_Channel.Types;

package body Crate_Tests is

   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ricemath_Fluid_Channel;

   package Float_Types is new Ricemath_Fluid_Channel.Types (Float);
   package Long_Types is new Ricemath_Fluid_Channel.Types (Long_Float);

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

   --  Given each fixture, when read, then all Go reader rows are retained.
   procedure Test_Fixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Ada.Containers.Count_Type;
      procedure Check (Name : String) is
         Original : constant Fixtures.Table := Fixtures.Read ("tests/fixtures/" & Name);
         Go_Copy : constant Fixtures.Table := Fixtures.Read ("go/testdata/fixtures/" & Name);
      begin
         Assert (Original.Rows.Length = Go_Copy.Rows.Length, "same Go row count");
         Assert (Original.Rows.Length = 2342, "Go TestFixtureTables row count");
         Assert (Fixtures.Col (Original, "function") = 1, "named column");
      end Check;
   begin
      Check ("values.tsv");
      Check ("values_f32.tsv");
   end Test_Fixture_Rows;

   --  Given a malformed row, when read, then the error names its source line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad.tsv";
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "one");
      Ada.Text_IO.Close (File);
      begin
         declare
            Data : constant Fixtures.Table := Fixtures.Read (Path);
         begin
            Assert (Data.Rows.Is_Empty, "bad row must raise an error");
            Assert (False, "bad row accepted");
         end;
      exception
         when E : Fixtures.Read_Error =>
            Assert (Ada.Strings.Fixed.Index
                      (Ada.Exceptions.Exception_Message (E), ":3:") > 0,
                    "error names line 3");
      end;
   end Test_Bad_Row;

   --  Given empty fields and CRLF, when read, then columns keep their positions.
   procedure Test_Reader_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/edges.tsv";
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# ignored");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b" & ASCII.HT & "c" & ASCII.CR);
      Ada.Text_IO.Put_Line (File, ASCII.HT & "middle" & ASCII.HT & ASCII.CR);
      Ada.Text_IO.Close (File);
      declare
         Data : constant Fixtures.Table := Fixtures.Read (Path);
         Row : constant Fixtures.Strings.Vector := Data.Rows (1);
      begin
         Assert (Row (1) = "" and Row (2) = "middle" and Row (3) = "", "empty fields");
         Assert (Fixtures.Col (Data, "c") = 3, "CRLF header");
      end;
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# only a comment");
      Ada.Text_IO.Close (File);
      begin
         declare
            Data : constant Fixtures.Table := Fixtures.Read (Path);
         begin
            Assert (Data.Columns.Is_Empty, "missing header must raise");
            Assert (False, "missing header accepted");
         end;
      exception
         when Fixtures.Read_Error => null;
      end;
   end Test_Reader_Edges;

   --  Given IEEE fields, when parsed, then special values and absence survive.
   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Bits is new Ada.Unchecked_Conversion
        (Long_Float, Interfaces.Unsigned_64);
      use type Interfaces.Unsigned_64;
      N : constant Long_Float := Fixtures.Num ("NaN");
   begin
      Assert (N /= N, "NaN");
      Assert (Bits (Fixtures.Num ("inf")) = 16#7ff0_0000_0000_0000#, "infinity");
      Assert (Bits (Fixtures.Num ("-inf")) = 16#fff0_0000_0000_0000#, "negative inf");
      Assert (not Fixtures.Opt ("-").Present, "absent number");
      Assert (Fixtures.Opt ("1.25").Value = 1.25, "decimal");
      Assert (Bits (Fixtures.Num ("-0")) = 16#8000_0000_0000_0000#, "signed zero");
      begin
         declare
            Bad : constant Long_Float := Fixtures.Num ("");
         begin
            Assert (Bad /= Bad, "empty number must fail");
            Assert (False, "empty number accepted");
         end;
      exception
         when Fixtures.Read_Error => null;
      end;
   end Test_Numbers;

   --  Given both types, when exact helpers run, then Rust constants and flags match.
   procedure Test_Float_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F is new Ricemath_Fluid_Channel.Floats (Float);
      package D is new Ricemath_Fluid_Channel.Floats (Long_Float);
      function Bits is new Ada.Unchecked_Conversion
        (Float, Interfaces.Unsigned_32);
      use type Interfaces.Unsigned_32;
      Nan : constant Long_Float := Fixtures.Num ("nan");
      procedure Equal (Actual, Expected : Long_Float; Message : String) is
      begin
         Assert (Actual = Expected, Message);
      end Equal;
   begin
      Equal (Long_Float (F.Mantissa_Digits), 24.0, "Float mantissa");
      Equal (Long_Float (D.Mantissa_Digits), 53.0, "Long_Float mantissa");
      Equal (Long_Float (F.Epsilon), 2.0 ** (-23), "Float epsilon");
      Equal (D.Epsilon, 2.0 ** (-52), "Long_Float epsilon");
      Equal (Long_Float (F.Min_Positive), 2.0 ** (-126), "smallest normal Float");
      Equal (D.Min_Positive, 2.0 ** (-1022), "smallest normal Long_Float");
      Assert (Bits (F.From_F64 (0.1)) = 16#3dcc_cccd#, "f64 to f32 rounding");
      Assert (Bits (F.Absolute (-0.0)) = 0, "absolute clears zero sign");
      Assert (D.Minimum (Nan, 2.0) = 2.0, "minimum NaN left");
      Assert (D.Is_Nan (D.Maximum (1.0, Nan)), "maximum NaN right");
      Assert (not D.Is_Finite (Fixtures.Num ("inf")), "infinity not finite");
      Assert (not D.Is_Finite (Nan) and D.Is_Finite (D.Max), "finite flag");
      Assert (F.To_F64 (F.Two * F.Half) = D.One, "exact conversions");
   end Test_Float_Helpers;

   --  Given fixture rows, when results are perturbed, then replay rejects them.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      generic
         type Real is digits <>;
      procedure Check (Path : String);
      procedure Check (Path : String) is
         package R is new Fixtures.Replay (Real);
         Data : constant Fixtures.Table := Fixtures.Read (Path);
         Selected : Fixtures.Table;
         Bad : Boolean := False;
         function Area (Variant : String; Args : R.Arguments) return R.Outcome is
            Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
            Width : constant Real := Real (Fixtures.Num (Variant (Slash + 1 .. Variant'Last)));
         begin
            return (Success => True, Value => Width * Args (1) * (if Bad then 2.0 else 1.0));
         end Area;
         Report : R.Report;
      begin
         Selected.Name := Data.Name;
         Selected.Columns := Data.Columns;
         for Row of Data.Rows loop
            if Row (Fixtures.Col (Data, "function")) = "flow_area"
              and then Ada.Strings.Fixed.Index
                (Row (Fixtures.Col (Data, "variant")), "rect/") = 1
              and then Row (Fixtures.Col (Data, "error")) = "-"
            then
               Selected.Rows.Append (Row);
            end if;
         end loop;
         Report := R.Run (Selected, "flow_area", Area'Access);
         Assert (Report.Rows > 0 and Report.X_Rows > 0, "replays O and X");
         Assert (Report.Mono_Steps > 0, "replays monotonic groups");
         Bad := True;
         begin
            Report := R.Run (Selected, "flow_area", Area'Access);
            Assert (False, "wrong result accepted");
         exception
            when R.Replay_Error => null;
         end;
         Bad := False;
         Selected.Rows.Reverse_Elements;
         begin
            Report := R.Run (Selected, "flow_area", Area'Access);
            Assert (False, "reversed monotonic rows accepted");
         exception
            when R.Replay_Error => null;
         end;
         begin
            Report := R.Run (Selected, "absent", Area'Access);
            Assert (False, "missing function accepted");
         exception
            when R.Replay_Error => null;
         end;
      end Check;
      procedure Check_Float is new Check (Float);
      procedure Check_Long is new Check (Long_Float);
   begin
      Check_Float ("tests/fixtures/values_f32.tsv");
      Check_Long ("tests/fixtures/values.tsv");
   end Test_Replay;

   overriding function Name (T : Crate_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_fluid_channel crate");
   end Name;

   overriding procedure Register_Tests (T : in out Crate_Test_Case) is
   begin
      Register_Routine (T, Test_Reader_Edges'Access, "reader edge cases");
      Register_Routine (T, Test_Numbers'Access, "numeric fields");
      Register_Routine (T, Test_Float_Helpers'Access, "exact float helpers");
      Register_Routine (T, Test_Replay'Access, "replay guards");
      Register_Routine (T, Test_Fixture_Rows'Access, "fixture row counts");
      Register_Routine (T, Test_Bad_Row'Access, "bad row line number");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "error texts equal Rust");
      Register_Routine (T, Test_Constants'Access, "constants, both types");
   end Register_Tests;

end Crate_Tests;
