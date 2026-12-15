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
      Assert (F32.Mantissa_Digits = 24 and F64.Mantissa_Digits = 53, "mantissa");
   end Test_Floats;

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
      Register_Routine (T, Test_Fixtures'Access, "fixture row counts equal Go");
      Register_Routine (T, Test_Bad_Row'Access, "bad fixture row names line");
      Register_Routine (T, Test_Floats'Access, "float helpers, both types");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "error texts equal Rust");
      Register_Routine (T, Test_Constants'Access, "constants, both types");
   end Register_Tests;

end Crate_Tests;
