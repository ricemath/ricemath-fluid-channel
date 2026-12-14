with Crate_Tests;

package body Crate_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Crate_Tests.Crate_Test_Case);
      return Result;
   end Suite;

end Crate_Suite;
