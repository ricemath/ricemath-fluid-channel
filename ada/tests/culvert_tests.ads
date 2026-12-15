with AUnit.Test_Cases;
--  Tests of the culvert package: fixture replay and ports of tests/culvert.rs.
--  SPARK_Mode is Off: tests compare floating-point results and parse fixtures.
package Culvert_Tests with SPARK_Mode => Off is
   type Culvert_Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Culvert_Test_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Culvert_Test_Case);
end Culvert_Tests;
