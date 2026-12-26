with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Conv_Tests;
with Fixture_Tests;
with Mode_Tests;
with Part4_Tests;
with Part5_Tests;
with Part6_Tests;
with Part7_Tests;
with Part8_Tests;
with Part9_Tests;
with Part10_Tests;
with Part11_Tests;
with Part12_Tests;
with Part13_Tests;
with GNAT.OS_Lib;

procedure Run_Tests is

   use type AUnit.Status;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result  : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item    : constant AUnit.Test_Cases.Test_Case_Access :=
        new Conv_Tests.Test_Case;
      Part_2  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Fixture_Tests.Test_Case;
      Part_3  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Mode_Tests.Test_Case;
      Part_5  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part5_Tests.Test_Case;
      Part_6  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part6_Tests.Test_Case;
      Part_7  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part7_Tests.Test_Case;
      Part_8  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part8_Tests.Test_Case;
      Part_9  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part9_Tests.Test_Case;
      Part_10 : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part10_Tests.Test_Case;
      Part_11 : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part11_Tests.Test_Case;
      Part_12 : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part12_Tests.Test_Case;
      Part_13 : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part13_Tests.Test_Case;
      Part_4  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Part4_Tests.Test_Case;
   begin
      Result.Add_Test (Item);
      Result.Add_Test (Part_2);
      Result.Add_Test (Part_3);
      Result.Add_Test (Part_4);
      Result.Add_Test (Part_5);
      Result.Add_Test (Part_6);
      Result.Add_Test (Part_7);
      Result.Add_Test (Part_8);
      Result.Add_Test (Part_9);
      Result.Add_Test (Part_10);
      Result.Add_Test (Part_11);
      Result.Add_Test (Part_12);
      Result.Add_Test (Part_13);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;

begin
   if Run (Reporter) /= AUnit.Success then
      GNAT.OS_Lib.OS_Exit (1);
   end if;
end Run_Tests;
