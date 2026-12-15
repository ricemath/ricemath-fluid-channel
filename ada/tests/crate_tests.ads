with AUnit.Test_Cases;

--  SPARK_Mode is Off: tests compare floating-point results and parse fixtures.
package Crate_Tests with SPARK_Mode => Off is
   type Crate_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Crate_Test_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Crate_Test_Case);
end Crate_Tests;
