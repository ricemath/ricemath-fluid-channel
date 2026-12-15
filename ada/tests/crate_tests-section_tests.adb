with Ricemath_Fluid_Channel.Section;
separate (Crate_Tests)
package body Section_Tests is
   package L is new Ricemath_Fluid_Channel.Section (Long_Float);
   package S is new Ricemath_Fluid_Channel.Section (Float);
   use L.Shapes;
   type Operation is (Area, Perimeter, Top, Radius, Centroid);
   type Names is array (Operation) of Text;
   Labels : constant Names :=
     [To_Text ("flow_area"), To_Text ("wetted_perimeter"), To_Text ("top_width"),
      To_Text ("hydraulic_radius"), To_Text ("centroid_depth")];
   generic
      type Real is digits <>;
      Suffix : String;
   package Checks is
      package C is new Ricemath_Fluid_Channel.Section (Real);
      function Call (Op : Operation; Item : C.Shapes.Section; Y : Real) return C.Result;
      procedure Replay;
      procedure Errors;
   end Checks;
   package body Checks is
      use C.Shapes;
      function Call (Op : Operation; Item : C.Shapes.Section; Y : Real) return C.Result is
        (case Op is
           when Area => C.Flow_Area (Item, Y),
           when Perimeter => C.Wetted_Perimeter (Item, Y),
           when Top => C.Top_Width (Item, Y),
           when Radius => C.Hydraulic_Radius (Item, Y),
           when Centroid => C.Centroid_Depth (Item, Y));
      --  Given all section fixture rows, when replayed, then O, X and P pass.
      procedure Replay is
         package F is new Fixture_Support (Real);
         Data : constant F.Table := F.Read ("tests/fixtures/values" & Suffix & ".tsv");
         Current : Operation := Area;
         function Evaluate (Variant : String; Args : F.Arguments) return F.Result is
            Slash, Second : Natural := 0;
            Item : C.Shapes.Section;
         begin
            for I in Variant'Range loop
               if Variant (I) = '/' then
                  if Slash = 0 then Slash := I; else Second := I; end if;
               end if;
            end loop;
            declare
               Dimension : constant Real := Real (F.Number
                 (Variant (Slash + 1 .. (if Second = 0 then Variant'Last else Second - 1))));
               Kind : constant String := Variant (Variant'First .. Slash - 1);
            begin
               if Kind = "rect" then Item := (Rectangular, Dimension);
               elsif Kind = "tri" then Item := (Triangular, Dimension);
               elsif Kind = "circ" then Item := (Circular, Dimension);
               else Item := (Trapezoidal, Dimension,
                             Real (F.Number (Variant (Second + 1 .. Variant'Last))));
               end if;
            end;
            declare
               R : constant C.Result := Call (Current, Item, Args (1));
            begin
               return (if R.Success then (True, R.Value) else (False, R.Fault));
            end;
         end Evaluate;
      begin
         for Op in Operation loop
            Current := Op;
            Assert (F.Replay (Data, Image (Labels (Op)), Evaluate'Access) = 79,
                    "all section rows: " & Image (Labels (Op)));
            declare
               Errors : Natural := 0;
            begin
               for Row of Data.Rows loop
                  if F.Field (Data, Row, "function") = Image (Labels (Op))
                    and then F.Field (Data, Row, "error") /= "-"
                  then Errors := Errors + 1;
                  end if;
               end loop;
               Assert (Errors = 17, "all section error rows");
            end;
         end loop;
      end Replay;
      --  Given bad dimensions and depths, when called, then the first Rust error wins.
      procedure Errors is
         procedure Bad (Item : C.Shapes.Section; Y : Real; Name, Reason : String) is
         begin
            for Op in Operation loop
               declare
                  R : constant C.Result := Call (Op, Item, Y);
               begin
                  Assert (not R.Success and then R.Fault.Kind = Invalid_Input
                          and then Message (R.Fault) =
                            "invalid input " & Name & ": " & Reason, "error order and text");
               end;
            end loop;
         end Bad;
      begin
         Bad ((Rectangular, 0.0), C.Math.Nan, "width", "must be greater than 0");
         Bad ((Trapezoidal, 0.0, -1.0), C.Math.Nan, "bottom_width", "must be greater than 0");
         Bad ((Trapezoidal, 1.0, -1.0), 1.0, "side_slope", "must be at least 0");
         Bad ((Triangular, 0.0), C.Math.Nan, "side_slope", "must be greater than 0");
         Bad ((Circular, C.Math.Infinity), C.Math.Nan, "diameter", "must be finite");
         Bad ((Circular, 1.0), 1.5, "depth", "must be at most the diameter of a circular section");
         Bad ((Rectangular, 1.0), C.Math.Nan, "depth", "must be finite");
         Bad ((Rectangular, 1.0), 0.0, "depth", "must be greater than 0");
         for Op in Operation loop
            declare
               R : constant C.Result := Call (Op, (Rectangular, Real'Last), Real'Last);
            begin
               Assert ((if Op = Top then R.Success and then R.Value = Real'Last
                       else not R.Success and then R.Fault.Kind = No_Value
                         and then Message (R.Fault) =
                           "no value: the result is not a finite value of the type"),
                       "nonfinite result");
            end;
         end loop;
      end Errors;
   end Checks;
   package C32 is new Checks (Float, "_f32");
   package C64 is new Checks (Long_Float, "");
   procedure Replay_32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C32.Replay;
   end Replay_32;
   procedure Replay_64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C64.Replay;
   end Replay_64;
   procedure Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C32.Errors;
      C64.Errors;
   end Errors;
   procedure Near (Got, Want, K : Long_Float) is
   begin
      Assert (abs (Got - Want) <= K * L.Math.Epsilon * abs Want, "geometry identity");
   end Near;
   --  Given component shapes, when combined, then areas and first moments add.
   procedure Parts is
      Trap : constant L.Shapes.Section := (Trapezoidal, 2.5, 1.25);
      Rect : constant L.Shapes.Section := (Rectangular, 2.5);
      Tri : constant L.Shapes.Section := (Triangular, 1.25);
      Flat : constant L.Shapes.Section := (Trapezoidal, 2.5, 0.0);
      Y : constant Long_Float := 0.8;
      A : constant Long_Float := L.Flow_Area (Trap, Y).Value;
   begin
      Near (L.Flow_Area (Flat, Y).Value, L.Flow_Area (Rect, Y).Value, 0.0);
      Near (L.Wetted_Perimeter (Flat, Y).Value, L.Wetted_Perimeter (Rect, Y).Value, 0.0);
      Near (A, L.Flow_Area (Rect, Y).Value + L.Flow_Area (Tri, Y).Value, 4.0);
      Near (A * L.Centroid_Depth (Trap, Y).Value,
            L.Flow_Area (Rect, Y).Value * L.Centroid_Depth (Rect, Y).Value
            + L.Flow_Area (Tri, Y).Value * L.Centroid_Depth (Tri, Y).Value, 8.0);
   end Parts;
   --  Given complementary depths, when combined, then a full circle results.
   procedure Complements is
      D : constant Long_Float := 1.25;
      Item : constant L.Shapes.Section := (Circular, D);
      Depths : constant array (1 .. 4) of Long_Float :=
        [1.0 / 1_048_576.0, 0.0625, 0.375, 0.5625];
   begin
      for Y of Depths loop
         Near (L.Flow_Area (Item, Y).Value + L.Flow_Area (Item, D - Y).Value,
               L.Flow_Area (Item, D).Value, 8.0);
         Near (L.Wetted_Perimeter (Item, Y).Value + L.Wetted_Perimeter (Item, D - Y).Value,
               L.Math.Pi * D, 8.0);
         Near (L.Top_Width (Item, Y).Value, L.Top_Width (Item, D - Y).Value, 4.0);
      end loop;
   end Complements;
   --  Given a length scale of four, when scaled, then each function has its physical scale.
   procedure Scaling is
      Small : constant array (1 .. 2) of L.Shapes.Section :=
        [(Circular, 0.75), (Trapezoidal, 0.75, 0.5)];
      Big : constant array (1 .. 2) of L.Shapes.Section :=
        [(Circular, 3.0), (Trapezoidal, 3.0, 0.5)];
   begin
      for I in Small'Range loop
         for Op in Operation loop
            Near (C64.Call (Op, Big (I), 1.2).Value,
                  (if Op = Area then 16.0 else 4.0) * C64.Call (Op, Small (I), 0.3).Value, 4.0);
         end loop;
      end loop;
   end Scaling;
   --  Given rounded f32 inputs, when both precisions run, then values agree within 64 eps.
   procedure Precision is
      Depths : constant array (1 .. 4) of Float := [1.0e-6, 1.0e-3, 0.2, 0.9];
   begin
      for Y of Depths loop
         for Op in Operation loop
            declare
               A : constant Float := C32.Call (Op, (S.Shapes.Circular, 1.2), Y).Value;
               B : constant Long_Float := C64.Call
                 (Op, (Circular, Long_Float (Float'(1.2))), Long_Float (Y)).Value;
            begin
               Assert (abs (Long_Float (A) - B) <= 64.0 * Long_Float (S.Math.Epsilon) * B,
                       "precision agreement");
            end;
         end loop;
      end loop;
   end Precision;
   --  Given full, half and series-boundary circles, when evaluated, then closed forms hold.
   procedure Circle_Limits is
      Full : constant L.Geometry_Result := L.Get_Geometry ((Circular, 2.0), 2.0);
      Half : constant S.Geometry_Result := S.Get_Geometry ((S.Shapes.Circular, 2.0), 1.0);
      Sin_One : constant Long_Float := L.Math.Math.Sin (1.0);
      Cos_One : constant Long_Float := L.Math.Math.Cos (1.0);
      Y : constant Long_Float := L.Math.Math.Sin (0.5) ** 2;
      G : constant Long_Float := 1.0 - Sin_One * Cos_One;
      F : constant Long_Float := 2.0 / 3.0 * Sin_One ** 3 - Cos_One * G;
      Boundary : constant L.Geometry_Result := L.Get_Geometry ((Circular, 1.0), Y);
   begin
      Assert (abs (Full.Value.Area - L.Math.Pi) <= 4.0 * L.Math.Epsilon, "full area");
      Assert (Full.Value.Top_Width = 0.0, "full top width");
      Assert (abs (Half.Value.Top_Width - 2.0) <= 4.0 * S.Math.Epsilon, "half top width");
      Assert (abs (Half.Value.First_Moment - 2.0 / 3.0) <= 8.0 * S.Math.Epsilon, "half moment");
      Near (Boundary.Value.Area, 0.25 * G, 8.0);
      Near (Boundary.Value.First_Moment, 0.125 * F, 32.0);
   end Circle_Limits;
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Parts;
      Complements;
      Scaling;
      Precision;
      Circle_Limits;
   end Properties;
end Section_Tests;
