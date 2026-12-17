with AUnit.Test_Cases;
--  Agreement of the compound-section and sediment ports with the Rust test tables.
--  SPARK_Mode is Off: tests compare floating-point results and parse tables.
package Expansion_Tests with SPARK_Mode => Off is
   type Expansion_Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Expansion_Test_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Expansion_Test_Case);
end Expansion_Tests;
