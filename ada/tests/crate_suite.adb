with Crate_Tests;
with Culvert_Tests;
with Expansion_Tests;

package body Crate_Suite is

   Case_1 : aliased Crate_Tests.Crate_Test_Case;
   Case_2 : aliased Culvert_Tests.Culvert_Test_Case;
   Case_3 : aliased Expansion_Tests.Expansion_Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Case_1'Access);
      Result.Add_Test (Case_2'Access);
      Result.Add_Test (Case_3'Access);
      return Result;
   end Suite;

end Crate_Suite;
