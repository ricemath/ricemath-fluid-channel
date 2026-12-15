with AUnit.Test_Cases;

package Crate_Tests is
   type Crate_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Crate_Test_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Crate_Test_Case);
end Crate_Tests;
