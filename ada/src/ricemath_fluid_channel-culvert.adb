package body Ricemath_Fluid_Channel.Culvert
  with SPARK_Mode => Off
is

   use Shapes;

   Passed : constant Result := (Success => True, Value => 0.0);

   function Invalid (Name, Reason : String) return Result is
     ((Success => False, Fault => Invalid_Input_Error (Name, Reason)));

   --  The checks of src/error.rs, in the same order.
   function Check_Finite (Name : String; V : Real) return Result is
     (if Math.Is_Finite (V) then Passed else Invalid (Name, "must be finite"));

   function Check_Non_Negative (Name : String; V : Real) return Result is
     (if not Math.Is_Finite (V) then Check_Finite (Name, V)
      elsif V >= 0.0 then Passed
      else Invalid (Name, "must be at least 0"));

   function Check_Positive (Name : String; V : Real) return Result is
     (if not Math.Is_Finite (V) or else V < 0.0 then Check_Non_Negative (Name, V)
      elsif V > 0.0 then Passed
      else Invalid (Name, "must be greater than 0"));

   --  A finite value, else No_Value (design point C3).
   function Value_Of (V : Real) return Result is
     (if Math.Is_Finite (V) then (Success => True, Value => V)
      else (Success => False,
            Fault => No_Value_Error ("the result is not a finite value of the type")));

   --  The barrel first (diameter, or span then rise), then length, n, entrance_loss.
   function Check_Culvert (Item : Shapes.Culvert) return Result is
      Step : Result := Passed;
   begin
      case Item.Shape.Kind is
         when Circular_Barrel =>
            Step := Check_Positive ("diameter", Item.Shape.Barrel_Diameter);
         when Box_Barrel =>
            Step := Check_Positive ("span", Item.Shape.Span);
            if Step.Success then
               Step := Check_Positive ("rise", Item.Shape.Rise);
            end if;
      end case;
      if Step.Success then
         Step := Check_Non_Negative ("length", Item.Length);
      end if;
      if Step.Success then
         Step := Check_Positive ("n", Item.N);
      end if;
      if Step.Success then
         Step := Check_Non_Negative ("entrance_loss", Item.Entrance_Loss);
      end if;
      return Step;
   end Check_Culvert;

   --  The area and the wetted perimeter of the full barrel.
   procedure Barrel_Geometry (Item : Barrel; A, P : out Real) is
   begin
      case Item.Kind is
         when Box_Barrel =>
            A := Item.Span * Item.Rise;
            P := (Item.Span + Item.Rise) * 2.0;
         when Circular_Barrel =>
            A := Math.Pi * Real (0.25) * (Item.Barrel_Diameter * Item.Barrel_Diameter);
            P := Math.Pi * Item.Barrel_Diameter;
      end case;
   end Barrel_Geometry;

   --  1 + ke + fric, with fric = 2 g n^2 L / (k^2 c^4) and c = (A / P)^(1/3).
   function Loss_Coefficient (Item : Shapes.Culvert; A, P, K, G : Real) return Real is
      C    : constant Real := Math.Cbrt (A / P);
      Fric : constant Real :=
        (G + G) * (Item.N * Item.N) * Item.Length / (K * K * (C * C * C * C));
   begin
      return 1.0 + Item.Entrance_Loss + Fric;
   end Loss_Coefficient;

   function Full_Loss (Item : Shapes.Culvert; Discharge, K, G : Real) return Result is
      A, P : Real;
   begin
      Barrel_Geometry (Item.Shape, A, P);
      declare
         Coefficient : constant Real := Loss_Coefficient (Item, A, P, K, G);
         V           : constant Real := Discharge / A;
      begin
         return Value_Of (Coefficient * (V * V) / (G + G));
      end;
   end Full_Loss;

   function Full_Discharge (Item : Shapes.Culvert; Loss, K, G : Real) return Result is
      A, P : Real;
   begin
      Barrel_Geometry (Item.Shape, A, P);
      declare
         Coefficient : constant Real := Loss_Coefficient (Item, A, P, K, G);
      begin
         return Value_Of (A * Math.Sqrt ((G + G) * Loss / Coefficient));
      end;
   end Full_Discharge;

   function Culvert_Full_Flow_Loss
     (Item : Shapes.Culvert; Discharge, K, G : Real) return Result
   is
      Step : Result := Check_Culvert (Item);
   begin
      if Step.Success then Step := Check_Non_Negative ("discharge", Discharge); end if;
      if Step.Success then Step := Check_Positive ("k", K); end if;
      if Step.Success then Step := Check_Positive ("g", G); end if;
      return (if Step.Success then Full_Loss (Item, Discharge, K, G) else Step);
   end Culvert_Full_Flow_Loss;

   function Culvert_Outlet_Control_Headwater
     (Item : Shapes.Culvert; Discharge, K, G, Outlet_Depth, Slope : Real) return Result
   is
      Step : Result := Check_Culvert (Item);
   begin
      if Step.Success then Step := Check_Non_Negative ("discharge", Discharge); end if;
      if Step.Success then Step := Check_Positive ("k", K); end if;
      if Step.Success then Step := Check_Positive ("g", G); end if;
      if Step.Success then Step := Check_Non_Negative ("outlet_depth", Outlet_Depth); end if;
      if Step.Success then Step := Check_Finite ("slope", Slope); end if;
      if Step.Success then Step := Full_Loss (Item, Discharge, K, G); end if;
      if not Step.Success then
         return Step;
      end if;
      return Value_Of (Outlet_Depth + Step.Value - Item.Length * Slope);
   end Culvert_Outlet_Control_Headwater;

   function Culvert_Full_Flow_Discharge
     (Item : Shapes.Culvert; Loss, K, G : Real) return Result
   is
      Step : Result := Check_Culvert (Item);
   begin
      if Step.Success then Step := Check_Non_Negative ("loss", Loss); end if;
      if Step.Success then Step := Check_Positive ("k", K); end if;
      if Step.Success then Step := Check_Positive ("g", G); end if;
      return (if Step.Success then Full_Discharge (Item, Loss, K, G) else Step);
   end Culvert_Full_Flow_Discharge;

   function Culvert_Outlet_Control_Discharge
     (Item : Shapes.Culvert; Headwater, K, G, Outlet_Depth, Slope : Real) return Result
   is
      Step : Result := Check_Culvert (Item);
   begin
      if Step.Success then Step := Check_Finite ("headwater", Headwater); end if;
      if Step.Success then Step := Check_Positive ("k", K); end if;
      if Step.Success then Step := Check_Positive ("g", G); end if;
      if Step.Success then Step := Check_Non_Negative ("outlet_depth", Outlet_Depth); end if;
      if Step.Success then Step := Check_Finite ("slope", Slope); end if;
      if not Step.Success then
         return Step;
      end if;
      declare
         Loss : constant Real := Headwater - Outlet_Depth + Item.Length * Slope;
      begin
         if Loss < 0.0 then
            return (Success => False, Fault => No_Value_Error ("headwater below zero flow"));
         end if;
         return Full_Discharge (Item, Loss, K, G);
      end;
   end Culvert_Outlet_Control_Discharge;

end Ricemath_Fluid_Channel.Culvert;
