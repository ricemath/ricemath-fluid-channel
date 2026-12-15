with Ada.Text_IO;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixture_Support;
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
         Near (F.Asin (0.0), 0.0);
         Near (F.Tan (0.0), 0.0);
         Near (F.Hypot (3.0, 4.0), 5.0);
         Near (F.Hypot (Real'Last / 4.0, Real'Last / 4.0),
               Real'Last / 4.0 * F.Sqrt (2.0));
         Near (F.Abs_Value (-2.0), 2.0);
         Assert (F.Min (1.0, 2.0) = 1.0 and F.Max (3.0, 2.0) = 3.0,
                 "min and max");
         Assert (F.From_F64 (0.5) = 0.5 and F.To_F64 (0.5) = 0.5, "conversions");
         Assert (not F.Is_Finite (F.Infinity) and F.Is_Nan (F.Nan), "IEEE flags");
         Assert (F.Min (F.Nan, 2.0) = 2.0 and F.Is_Nan (F.Max (1.0, F.Nan)),
                 "NaN comparisons");
      end Check;
      procedure Check_32 is new Check (Float);
      procedure Check_64 is new Check (Long_Float);
   begin
      Check_32;
      Check_64;
      Assert (Integer'Image (F32.Mantissa_Digits) = " 24"
              and Integer'Image (F64.Mantissa_Digits) = " 53", "mantissa");
   end Test_Floats;

   --  Given fixture numbers, when parsed, then IEEE and missing fields stay distinct.
   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
   begin
      Assert (F64.Is_Nan (Fixtures.Number ("nan")), "NaN field");
      Assert (not F64.Is_Finite (Fixtures.Number ("inf")), "infinity field");
      Assert (Fixtures.Number ("-inf") < 0.0, "negative infinity");
      begin
         declare
            N : constant Long_Float := Fixtures.Number ("bad");
         begin
            Assert (N = 0.0, "bad number accepted");
            Assert (False, "bad number must raise");
         end;
      exception
         when Fixtures.Fixture_Error => null;
      end;
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/empty.tsv");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, ASCII.HT & "");
      Ada.Text_IO.Close (File);
      declare
         Data : constant Fixtures.Table := Fixtures.Read ("target/ada/empty.tsv");
      begin
         Assert (Fixtures.Field (Data, Data.Rows (1), "a") = ""
                 and Fixtures.Field (Data, Data.Rows (1), "b") = "", "empty fields");
      end;
   end Test_Numbers;

   --  Given generated rows, when replayed, then O, X, P and errors are checked.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Source : constant Fixtures.Table := Fixtures.Read ("tests/fixtures/values.tsv");
      Data : Fixtures.Table;
      Cursor : Positive := 1;
      Wrong : Boolean := False;
      function Echo (Variant : String; Args : Fixtures.Arguments) return Fixtures.Result is
         pragma Unreferenced (Variant, Args);
         Item : constant Fixtures.Row := Data.Rows (Cursor);
         Want : constant String := Fixtures.Field (Data, Item, "error");
      begin
         Cursor := Cursor + 1;
         if Wrong then
            return (Success => True, Value => F64.Nan);
         elsif Want = "-" then
            return (Success => True, Value => Fixtures.Number
                    (Fixtures.Field (Data, Item, "o")));
         elsif Want = "NoValue" then
            return (Success => False, Fault => No_Value_Error ("test"));
         elsif Want (Want'First .. Want'First + 12) = "InvalidInput:" then
            return (Success => False, Fault => Invalid_Input_Error
                    (Want (Want'First + 13 .. Want'Last), "test"));
         else
            return (Success => False, Fault => Out_Of_Range_Error
                    (Want (Want'First + 11 .. Want'Last), "test"));
         end if;
      end Echo;
      R : Fixtures.Report;
   begin
      Data.Columns := Source.Columns;
      for Item of Source.Rows loop
         if Fixtures.Field (Source, Item, "function") = "flow_area" then
            Data.Rows.Append (Item);
         end if;
      end loop;
      R := Fixtures.Replay (Data, "flow_area", Echo'Access);
      Assert (R.Failures = 0 and R.Error_Rows > 0 and R.X_Rows > 0
              and R.Mono_Steps > 0, "oracle replay and routes");
      Wrong := True;
      Cursor := 1;
      R := Fixtures.Replay (Data, "flow_area", Echo'Access);
      Assert (R.Failures > 0, "NaN and incorrect errors rejected");
      R := Fixtures.Replay (Data, "absent", Echo'Access);
      Assert (R.Failures = 1 and R.Rows = 0, "missing function rejected");
   end Test_Replay;

   --  Given exact O values, when X or P is wrong, then its route alone fails.
   procedure Test_Replay_Bounds (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Source : constant Fixtures.Table := Fixtures.Read ("tests/fixtures/values.tsv");
      Data : Fixtures.Table;
      Cursor : Positive := 1;
      function Echo (Variant : String; Args : Fixtures.Arguments) return Fixtures.Result is
         pragma Unreferenced (Variant, Args);
         Item : constant Fixtures.Row := Data.Rows (Cursor);
      begin
         Cursor := Cursor + 1;
         return (True, Fixtures.Number (Fixtures.Field (Data, Item, "o")));
      end Echo;
      procedure Set (Index : Positive; Name, Text : String) is
         Item : Fixtures.Row := Data.Rows (Index);
      begin
         Item.Fields.Replace_Element (Fixtures.Col (Data, Name), Text);
         Data.Rows.Replace_Element (Index, Item);
      end Set;
      R : Fixtures.Report;
   begin
      Data.Columns := Source.Columns;
      Data.Rows.Append (Source.Rows (1));
      Data.Rows.Append (Source.Rows (2));
      Set (1, "scale", "0");
      Set (2, "scale", "0");
      Set (1, "x", "-");
      Set (2, "x", "-");
      R := Fixtures.Replay (Data, "flow_area", Echo'Access);
      Assert (R.Failures = 0, "zero bound accepts exact oracle");
      Set (1, "o", "0");
      Set (1, "x", "0");
      Set (1, "scale", "0");
      --  A negative k produces a negative bound; no finite error is within it.
      Set (1, "scale", "1");
      Set (1, "k", "-1");
      Cursor := 1;
      R := Fixtures.Replay (Data, "flow_area", Echo'Access);
      Assert (R.Failures >= 2, "O and X reject negative bounds");
      Assert (Ada.Strings.Fixed.Index (R.Messages (1), "route O") > 0
              and Ada.Strings.Fixed.Index (R.Messages (2), "route X") > 0,
              "route diagnostics");
      Set (1, "k", "0");
      Set (1, "x", "-");
      Set (1, "mono", "down");
      Set (2, "mono", "down");
      Cursor := 1;
      R := Fixtures.Replay (Data, "flow_area", Echo'Access);
      Assert (R.Failures = 1 and R.Mono_Steps = 1, "P alone rejects wrong direction");
      Assert (Ada.Strings.Fixed.Index (R.Messages (1), "route P") > 0, "P diagnostic");
   end Test_Replay_Bounds;

   --  Given f32 rows, when arithmetic replays, then its row bounds apply.
   procedure Test_Replay_32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Small is new Fixture_Support (Float);
      Source : constant Small.Table := Small.Read ("tests/fixtures/values_f32.tsv");
      Data : Small.Table;
      Wrong : Boolean := False;
      function Area (Variant : String; Args : Small.Arguments) return Small.Result is
         Width : constant Float := Float (Small.Number (Variant (Variant'First + 5 .. Variant'Last)));
      begin
         return (True, Width * Args (1) + (if Wrong then 1.0 else 0.0));
      end Area;
      R : Small.Report;
   begin
      Data.Columns := Source.Columns;
      for Item of Source.Rows loop
         if Small.Field (Source, Item, "function") = "flow_area"
           and Small.Field (Source, Item, "variant") = "rect/3"
           and Small.Field (Source, Item, "error") = "-"
         then
            Data.Rows.Append (Item);
         end if;
      end loop;
      R := Small.Replay (Data, "flow_area", Area'Access);
      Assert (R.Failures = 0 and R.Rows > 0, "Float arithmetic within row bounds");
      Wrong := True;
      R := Small.Replay (Data, "flow_area", Area'Access);
      Assert (R.Failures > 0, "Float replay rejects wrong result");
   end Test_Replay_32;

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

   overriding function Name (T : Crate_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_fluid_channel crate");
   end Name;

   overriding procedure Register_Tests (T : in out Crate_Test_Case) is
   begin
      Register_Routine (T, Test_Replay_Bounds'Access, "replay bound guards");
      Register_Routine (T, Test_Replay_32'Access, "Float replay arithmetic");
      Register_Routine (T, Test_Numbers'Access, "fixture numeric fields");
      Register_Routine (T, Test_Replay'Access, "replay accepts and rejects results");
      Register_Routine (T, Test_Fixtures'Access, "fixture row counts equal Go");
      Register_Routine (T, Test_Bad_Row'Access, "bad fixture row names line");
      Register_Routine (T, Test_Floats'Access, "float helpers, both types");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "error texts equal Rust");
      Register_Routine (T, Test_Constants'Access, "constants, both types");
   end Register_Tests;

end Crate_Tests;
