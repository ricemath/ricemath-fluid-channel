with AUnit.Assertions;
with Crate_Tests;
with Ricemath_Fluid_Channel.Culvert;
package body Culvert_Tests is
   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ricemath_Fluid_Channel;

   --  Given the fixture rows of the four culvert functions, when they are replayed,
   --  then every row passes, error rows by kind and input name, with the Rust counts.
   generic
      type Real is digits <>;
      Suffix : String;
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F is new Crate_Tests.Fixture_Support (Real);
      package C is new Ricemath_Fluid_Channel.Culvert (Real);
      use C.Shapes;
      Main : constant F.Table := F.Read ("tests/fixtures/values" & Suffix & ".tsv");
      Inverse : constant F.Table := F.Read ("tests/data/culvert_inverse" & Suffix & ".tsv");
      --  circ/<diameter> or box/<span>/<rise>, parsed as Long_Float then converted.
      function Item_Of (Variant : String; A : F.Arguments) return C.Shapes.Culvert is
         Slash : Natural := 0;
         Second : Natural := 0;
      begin
         for I in Variant'Range loop
            if Variant (I) = '/' then
               if Slash = 0 then Slash := I; else Second := I; end if;
            end if;
         end loop;
         if Second = 0 then
            return (Shape => (Circular_Barrel, Real (F.Number (Variant (Slash + 1 .. Variant'Last)))),
                    Length => A (2), N => A (3), Entrance_Loss => A (4));
         end if;
         return (Shape => (Box_Barrel, Real (F.Number (Variant (Slash + 1 .. Second - 1))),
                           Real (F.Number (Variant (Second + 1 .. Variant'Last)))),
                 Length => A (2), N => A (3), Entrance_Loss => A (4));
      end Item_Of;
      function Wrap (R : C.Result) return F.Result is
        (if R.Success then (True, R.Value) else (False, R.Fault));
      function Loss (V : String; A : F.Arguments) return F.Result is
        (Wrap (C.Culvert_Full_Flow_Loss (Item_Of (V, A), A (1), A (5), A (6))));
      function Head (V : String; A : F.Arguments) return F.Result is
        (Wrap (C.Culvert_Outlet_Control_Headwater (Item_Of (V, A), A (1), A (5), A (6), A (7), A (8))));
      function Discharge (V : String; A : F.Arguments) return F.Result is
        (Wrap (C.Culvert_Full_Flow_Discharge (Item_Of (V, A), A (1), A (5), A (6))));
      function Outlet (V : String; A : F.Arguments) return F.Result is
        (Wrap (C.Culvert_Outlet_Control_Discharge (Item_Of (V, A), A (1), A (5), A (6), A (7), A (8))));
   begin
      Assert (F.Replay (Main, "culvert_full_flow_loss", Loss'Access) = 48, "loss rows");
      Assert (F.Replay (Main, "culvert_outlet_control_headwater", Head'Access) = 78, "headwater rows");
      Assert (F.Replay (Inverse, "culvert_full_flow_discharge", Discharge'Access) = 12, "discharge rows");
      Assert (F.Replay (Inverse, "culvert_outlet_control_discharge", Outlet'Access) = 12, "outlet rows");
   end Replay_All;

   procedure Replay_32 is new Replay_All (Float, "_f32");
   procedure Replay_64 is new Replay_All (Long_Float, "");

   package L is new Ricemath_Fluid_Channel.Culvert (Long_Float);
   use L.Shapes;
   Circle : constant Barrel := (Circular_Barrel, 1.2);
   Box    : constant Barrel := (Box_Barrel, 2.0, 1.5);

   Barrels : constant array (1 .. 2) of Barrel := [Circle, Box];

   function Loss_At(B : Barrel; Length, Q : Long_Float) return Long_Float is
     (L.Culvert_Full_Flow_Loss ((B, Length, 0.013, 0.5), Q, 1.0, 9.80665).Value);

   --  Given two barrels, when discharge or length grows, then the loss rises (route P).
   procedure Test_Rises (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Discharges : constant array (1 .. 3) of Long_Float := [0.5, 1.0, 5.0];
      Lengths    : constant array (1 .. 3) of Long_Float := [0.0, 30.0, 100.0];
   begin
      for B of Barrels loop
         for Len of Lengths loop
            Assert (Loss_At (B, Len, Discharges (1)) < Loss_At (B, Len, Discharges (2))
                    and Loss_At (B, Len, Discharges (2)) < Loss_At (B, Len, Discharges (3)),
                    "discharge");
         end loop;
         for Q of Discharges loop
            Assert (Loss_At (B, Lengths (1), Q) < Loss_At (B, Lengths (2), Q)
                    and Loss_At (B, Lengths (2), Q) < Loss_At (B, Lengths (3), Q), "length");
         end loop;
      end loop;
   end Test_Rises;

   --  Given length 0, when the loss is found, then it is (1 + ke) V^2 / (2 g) within 1e-14.
   procedure Test_Zero_Length (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      G : constant Long_Float := 9.80665;
      Pi_D : constant Long_Float := 3.141_592_653_589_793;
      Areas : constant array (1 .. 2) of Long_Float := [Pi_D * 0.25 * (1.2 * 1.2), 2.0 * 1.5];
      Shapes : constant array (1 .. 2) of Barrel := [Circle, Box];
   begin
      for I in 1 .. 2 loop
         declare
            V : constant Long_Float := 1.0 / Areas (I);
            Want : constant Long_Float := 1.5 * (V * V) / (2.0 * G);
         begin
            Assert (abs (Loss_At (Shapes (I), 0.0, 1.0) - Want) <= 1.0e-14 * abs Want, "entrance and exit");
         end;
      end loop;
   end Test_Zero_Length;

   --  Given slope 0 and S, when the headwater is found, then it falls by L S.
   procedure Test_Slope (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for B of Barrels loop
         declare
            Item : constant L.Shapes.Culvert := (B, 30.0, 0.013, 0.5);
            Flat : constant L.Result := L.Culvert_Outlet_Control_Headwater (Item, 1.0, 1.0, 9.80665, 1.0, 0.0);
            Down : constant L.Result := L.Culvert_Outlet_Control_Headwater (Item, 1.0, 1.0, 9.80665, 1.0, 0.01);
         begin
            Assert (abs (Flat.Value - Down.Value - 0.3) <= 1.0e-12, "slope");
         end;
      end loop;
   end Test_Slope;

   --  Given zero discharge, a zero rise or a negative length, then the loss is 0 or the
   --  error names the input (rise first, as the barrel is checked first).
   procedure Test_Rejected (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Flat : constant L.Result :=
        L.Culvert_Full_Flow_Loss (((Box_Barrel, 2.0, 0.0), 30.0, 0.013, 0.5), 1.0, 1.0, 9.80665);
      Negative : constant L.Result := L.Culvert_Full_Flow_Loss ((Box, -1.0, 0.013, 0.5), 1.0, 1.0, 9.80665);
      Dry : constant L.Result := L.Culvert_Outlet_Control_Discharge
        (((Circular_Barrel, 1.2), 8.0, 0.013, 0.5), 1.0, 1.0, 9.81, 2.0, 0.125);
   begin
      Assert (Loss_At (Box, 30.0, 0.0) = 0.0, "zero discharge");
      Assert (not Flat.Success and then Flat.Fault.Kind = Invalid_Input
              and then Image (Flat.Fault.Name) = "rise", "rise");
      Assert (not Negative.Success and then Image (Negative.Fault.Name) = "length", "length");
      Assert (Message (Negative.Fault) = "invalid input length: must be at least 0", "text");
      Assert (not Dry.Success and then Dry.Fault.Kind = No_Value
              and then Message (Dry.Fault) = "no value: headwater below zero flow", "below zero flow");
   end Test_Rejected;

   --  Given the Float and Long_Float instances, when both run, then they agree within 16 eps.
   procedure Test_Float_Agrees (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package S is new Ricemath_Fluid_Channel.Culvert (Float);
      Narrow : constant S.Result := S.Culvert_Full_Flow_Loss
        (((S.Shapes.Box_Barrel, 2.0, 1.5), 30.0, 0.013, 0.5), 1.0, 1.0, 9.80665);
      Wide : constant L.Result := L.Culvert_Full_Flow_Loss
        ((Box, 30.0, Long_Float (Float (0.013)), Long_Float (Float (0.5))), 1.0, 1.0,
         Long_Float (Float (9.80665)));
   begin
      Assert (Narrow.Success and Wide.Success, "both values");
      Assert (abs (Long_Float (Narrow.Value) - Wide.Value)
              <= 16.0 * Long_Float (Float'Model_Epsilon) * abs Wide.Value, "f32 agrees with f64");
   end Test_Float_Agrees;

   overriding function Name (T : Culvert_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("culvert");
   end Name;

   overriding procedure Register_Tests (T : in out Culvert_Test_Case) is
   begin
      Register_Routine (T, Replay_32'Access, "culvert replay, Float");
      Register_Routine (T, Replay_64'Access, "culvert replay, Long_Float");
      Register_Routine (T, Test_Rises'Access, "loss rises with discharge and length");
      Register_Routine (T, Test_Zero_Length'Access, "zero length is entrance and exit");
      Register_Routine (T, Test_Slope'Access, "headwater falls with slope");
      Register_Routine (T, Test_Rejected'Access, "zero discharge and rejected inputs");
      Register_Routine (T, Test_Float_Agrees'Access, "Float agrees with Long_Float");
   end Register_Tests;
end Culvert_Tests;
