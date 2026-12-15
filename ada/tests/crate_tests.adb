with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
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
         if Data.Columns.Is_Empty then
            raise Fixture_Error with Path & ":" & Image (Line_Number) & ": missing header";
         end if;
         return Data;
      exception
         when others =>
            if Ada.Text_IO.Is_Open (File) then Ada.Text_IO.Close (File); end if;
            raise;
      end Read;
      function Col (Data : Table; Name : String) return Positive is
        (Positive (Data.Columns.Find_Index (Name)));
      function Field (Data : Table; Item : Row; Name : String) return String is
        (Item.Fields (Col (Data, Name)));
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
      function Group_Key (Data : Table; Item : Row) return String is
         use Ada.Strings.Unbounded;
         Key : Unbounded_String := To_Unbounded_String (Field (Data, Item, "variant"));
      begin
         for I in 2 .. 8 loop
            Append (Key, ASCII.HT & Field (Data, Item, "a" & Image (I)));
         end loop;
         return To_String (Key);
      end Group_Key;
      type Previous is record
         Y, Bound : Long_Float;
      end record;
      package History is new Ada.Containers.Vectors (Positive, Previous);
      type Replay_State is record
         Keys : Texts.Vector;
         Last : History.Vector;
      end record;
      procedure Check (OK : Boolean; Why : String) is
      begin
         if not OK then raise Fixture_Error with Why; end if;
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

   overriding function Name (T : Crate_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_fluid_channel crate");
   end Name;

   overriding procedure Register_Tests (T : in out Crate_Test_Case) is
   begin
      Register_Routine (T, Replay_32'Access, "Float helpers and replay");
      Register_Routine (T, Replay_64'Access, "Long_Float helpers and replay");
      Register_Routine (T, Test_Bad_Row'Access, "bad fixture row names line");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "error texts equal Rust");
      Register_Routine (T, Test_Constants'Access, "constants, both types");
   end Register_Tests;

end Crate_Tests;
