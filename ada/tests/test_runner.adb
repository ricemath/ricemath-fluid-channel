with AUnit.Reporter.Text;
with AUnit.Run;
with Crate_Suite;

procedure Test_Runner is
   procedure Runner is new AUnit.Run.Test_Runner (Crate_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
end Test_Runner;
