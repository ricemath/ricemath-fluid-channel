with Ricemath_Fluid_Channel.Critical;
with Ricemath_Fluid_Channel.Solve;
separate (Crate_Tests)
package body Critical_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   package Checks is
      package C is new Ricemath_Fluid_Channel.Critical (Real);
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Properties;
   end Checks;
   package body Checks is
      use C.Shapes;
      --  Given every critical fixture, when evaluated, then O, X, P and errors agree.
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         package F is new Fixture_Support (Real);
         Data : constant F.Table := F.Read ("tests/fixtures/values" & Suffix & ".tsv");
         Critical : Boolean := False;
         Errors : Natural := 0;
         function Evaluate (Variant : String; Args : F.Arguments) return F.Result is
            Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
            Second : constant Natural := Ada.Strings.Fixed.Index (Variant, "/", Slash + 1);
            Dimension : constant Real := Real (F.Number
              (Variant (Slash + 1 .. (if Second = 0 then Variant'Last else Second - 1))));
            Kind : constant String := Variant (Variant'First .. Slash - 1);
            Item : constant C.Shapes.Section :=
              (if Kind = "rect" then (Rectangular, Dimension)
               elsif Kind = "tri" then (Triangular, Dimension)
               elsif Kind = "circ" then (Circular, Dimension)
               else (Trapezoidal, Dimension,
                     Real (F.Number (Variant (Second + 1 .. Variant'Last)))));
            R : constant C.Result :=
              (if Critical then C.Critical_Depth (Item, Args (1), Args (2))
               else C.Froude_Number (Item, Args (1), Args (2), Args (3)));
         begin
            if not R.Success then Errors := Errors + 1; end if;
            return (if R.Success then (True, R.Value) else (False, R.Fault));
         end Evaluate;
      begin
         Assert (F.Replay (Data, "froude_number", Evaluate'Access) = 146, "Froude rows");
         Assert (Errors = 22, "Froude error rows");
         Critical := True;
         Errors := 0;
         Assert (F.Replay (Data, "critical_depth", Evaluate'Access) = 75, "critical rows");
         Assert (Errors = 19, "critical error rows");
      end Replay;
      --  Given invalid inputs, when evaluated, then the first Rust check and text win.
      procedure Error_Order is
         procedure Bad (Item : C.Shapes.Section; Y, Q, G : Real;
                        Name, Reason : String; Critical : Boolean := True) is
            R : constant C.Result :=
              (if Critical then C.Critical_Depth (Item, Q, G)
               else C.Froude_Number (Item, Y, Q, G));
         begin
            Assert (not R.Success and then R.Fault.Kind = Invalid_Input
                    and then Message (R.Fault) = "invalid input " & Name & ": " & Reason,
                    "critical error order and text: " & Name);
         end Bad;
      begin
         Bad ((Triangular, C.Math.Nan), 1.0, -1.0, 0.0, "side_slope", "must be finite");
         Bad ((Circular, -1.0), 0.0, 0.0, 0.0, "diameter", "must be at least 0");
         Bad ((Circular, 1.0), 1.0, 0.0, 9.8, "discharge", "must be greater than 0");
         Bad ((Rectangular, 1.0), 1.0, 1.0, 0.0, "g", "must be greater than 0");
         Bad ((Circular, 1.0), 1.0, -1.0, 9.81, "discharge", "must be at least 0", False);
         Bad ((Rectangular, 1.0), 1.0, 1.0, 0.0, "g", "must be greater than 0", False);
         Bad ((Rectangular, 0.0), 0.0, -1.0, 0.0, "width", "must be greater than 0", False);
         Bad ((Circular, 1.0), 2.0, -1.0, 0.0, "depth",
              "must be at most the diameter of a circular section", False);
         Bad ((Rectangular, 1.0), 0.0, -1.0, 0.0, "depth", "must be greater than 0", False);
      end Error_Order;
      --  Given monotone functions, when solved, then endpoints, growth and errors match Rust.
      procedure Solver_Properties is
         package S is new Ricemath_Fluid_Channel.Solve (Real);
         Calls : Natural := 0;
         function Identity (X : Real) return S.Result is
         begin
            Calls := Calls + 1;
            return (True, X);
         end Identity;
         function Falling (X : Real) return S.Result is ((True, 1.0 / X));
         function Rising (X : Real) return S.Result is ((True, X * X + X));
         function Broken (X : Real) return S.Result is
           (if X > 0.5 then (False, No_Convergence_Error ("test")) else (True, X));
         R : S.Result;
         procedure Near (Got : S.Result; Want : Real) is
         begin
            Assert (Got.Success and then abs (Got.Value - Want) <=
                      4.0 * C.Math.Epsilon * abs Want, "solver root");
         end Near;
      begin
         Near (S.Solve_Monotone (Rising'Access, 0.0, 10.0, S.No_Growth, 6.0), 2.0);
         Near (S.Solve_Monotone (Falling'Access, 0.25, 4.0, S.No_Growth, 3.0), 1.0 / 3.0);
         R := S.Solve_Monotone (Identity'Access, 0.0, 1.0, S.No_Growth, 0.0);
         Assert (R.Success and then R.Value = 0.0, "lower endpoint");
         Near (S.Solve_Monotone (Identity'Access, 0.0, 1.0, S.No_Growth, 1.0), 1.0);
         Calls := 0;
         R := S.Solve_Monotone (Identity'Access, 0.0, 1.0, S.No_Growth, 2.0);
         Assert (not R.Success and then Message (R.Fault) =
                   "no value: no value of the branch gives the target" and then Calls = 2,
                 "growth stops before evaluation");
         Near (S.Solve_Monotone (Identity'Access, 1.0, 2.0, S.Up, 1.0e30), 1.0e30);
         Near (S.Solve_Monotone (Falling'Access, 0.5, 1.0, S.Down, 1.0e30), 1.0e-30);
         R := S.Solve_Monotone (Identity'Access, 0.5, 1.0, S.Down, -1.0);
         Assert (not R.Success and then R.Fault.Kind = No_Value, "down growth limit");
         R := S.Solve_Monotone (Broken'Access, 0.0, 1.0, S.No_Growth, 0.25);
         Assert (not R.Success and then Message (R.Fault) = "no convergence: test",
                 "solver error passes through");
      end Solver_Properties;
      --  Given the four shapes, when critical depth is found, then balance and Fr hold.
      procedure Properties is
         Sections : constant array (1 .. 4) of C.Shapes.Section :=
           [(Rectangular, 3.0), (Trapezoidal, 2.0, 1.5),
            (Triangular, 0.75), (Circular, 1.2)];
         Flows : constant array (1 .. 5) of Real := [1.0e-3, 0.4, 0.5, 2.0, 3.0];
         G64 : constant Long_Float := 9.80665;
         G : constant Real := Real (G64);
         Item : constant C.Shapes.Section := (Circular, Real (Long_Float'(0.6)));
         Low : constant Real := C.Critical_Depth (Item, 0.01, 9.81).Value;
         High : constant Real := C.Critical_Depth (Item, 0.1, 9.81).Value;
         Moon : constant Real := C.Critical_Depth (Item, 0.01, 1.62).Value;
      begin
         Error_Order;
         Solver_Properties;
         Assert (Low < High and then Low < Moon, "critical depth order");
         for Item of Sections loop
            for Q of Flows loop
               declare
                  Y : constant Real := C.Critical_Depth (Item, Q, G).Value;
                  A : constant Real := C.Geometry.Flow_Area (Item, Y).Value;
                  W : constant Real := C.Geometry.Top_Width (Item, Y).Value;
                  Lhs : constant Real := Q * Q * W;
                  Rhs : constant Real := G * A * A * A;
                  Fr : constant Real := C.Froude_Number (Item, Y, Q, G).Value;
               begin
                  Assert (abs (Lhs - Rhs) <= 1024.0 * C.Math.Epsilon * abs Rhs,
                          "critical flow balance");
                  Assert (abs (Fr - 1.0) <=
                            (if Real'Digits > 6 then 1.0e-12 else 32.0 * C.Math.Epsilon),
                          "Froude number is one");
                  Assert (C.Froude_Number (Item, 0.9 * Y, Q, G).Value > 1.0,
                          "supercritical below root");
                  Assert (C.Froude_Number (Item, 1.1 * Y, Q, G).Value < 1.0,
                          "subcritical above root");
               end;
            end loop;
         end loop;
         Assert (C.Froude_Number ((Circular, 1.0), 1.0, 1.0, G).Value = 0.0,
                 "full circle Froude number");
         Assert (C.Froude_Number ((Rectangular, 1.0), 1.0, 0.0, G).Value = 0.0,
                 "zero discharge Froude number");
      end Properties;
   end Checks;
   package C32 is new Checks (Float, "_f32");
   package C64 is new Checks (Long_Float, "");
   procedure Replay_32 (T : in out AUnit.Test_Cases.Test_Case'Class) renames C32.Replay;
   procedure Replay_64 (T : in out AUnit.Test_Cases.Test_Case'Class) renames C64.Replay;
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C32.Properties;
      C64.Properties;
   end Properties;
end Critical_Tests;
