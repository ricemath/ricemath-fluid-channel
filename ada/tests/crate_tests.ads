with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ricemath_Fluid_Channel;
with Ricemath_Fluid_Channel.Floats;

with AUnit.Test_Cases;

--  SPARK_Mode is Off: tests compare floating-point results and parse fixtures.
package Crate_Tests with SPARK_Mode => Off is
   --  SPARK_Mode is Off: test replay uses float arithmetic and dynamic tables.
   generic
      type Real is digits <>;
   package Fixture_Support with SPARK_Mode => Off is
      package Texts is new Ada.Containers.Indefinite_Vectors (Positive, String);
      type Row is record
         Fields : Texts.Vector;
         Line   : Positive;
      end record;
      package Row_Lists is new Ada.Containers.Vectors (Positive, Row);
      type Table is record
         Columns : Texts.Vector;
         Rows    : Row_Lists.Vector;
      end record;
      Fixture_Error : exception;
      --  Paths are relative to the process directory. Comments start with '#'.
      --  Empty fields stay empty; '-' is the absent-number marker in replay.
      function Read (Path : String) return Table;
      function Col (Data : Table; Name : String) return Positive;
      function Field (Data : Table; Item : Row; Name : String) return String;
      --  Parse decimal fields and nan, inf, -inf. Invalid text raises Fixture_Error.
      function Number (Text : String) return Long_Float;
      type Arguments is array (Positive range <>) of Real;
      type Result (Success : Boolean := True) is record
         case Success is
            when True => Value : Real;
            when False => Fault : Ricemath_Fluid_Channel.Error;
         end case;
      end record;
      type Report is record
         Rows, Error_Rows, X_Rows, Mono_Steps, Failures : Natural := 0;
         Worst : Long_Float := 0.0;
         Messages : Texts.Vector;
      end record;
      --  O: error <= k * epsilon * scale; X adds abs (x - o).
      --  P: steps against mono <= 2 * max (current bound, previous bound).
      --  Error rows match the error kind and input name. No matching rows fails.
      --  Failure messages name the source line and route.
      function Replay (Data : Table; Name : String; Evaluate : not null access function
        (Variant : String; Args : Arguments) return Result) return Report;
      package Floats is new Ricemath_Fluid_Channel.Floats (Real);
   end Fixture_Support;

   type Crate_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Crate_Test_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Crate_Test_Case);
end Crate_Tests;
