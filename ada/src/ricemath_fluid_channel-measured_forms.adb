with Ricemath_Fluid_Channel.Types;
package body Ricemath_Fluid_Channel.Measured_Forms with SPARK_Mode => Off is
   use type Unc.Note_Kind;
   type Vector is array (Positive range <>) of Real;
   type Slots is array (Positive range <>) of Measured;

   type Sample (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Real := 0.0;
         when False => Fault : Error;
      end case;
   end record;

   function Of_Weir (R : Weir_Plain.Result) return Sample is
     (if R.Success then (True, R.Value) else (False, R.Fault));

   function Of_Expansion (R : Expansion_Plain.Result) return Sample is
     (if R.Success then (True, R.Value) else (False, R.Fault));

   function Of_Result (R : Uniform_Plain.Result) return Sample is
     (if R.Success then (True, R.Value) else (False, R.Fault));
   function Of_Result (R : Critical_Plain.Result) return Sample is
     (if R.Success then (True, R.Value) else (False, R.Fault));
   function Of_Result (R : Energy_Plain.Result) return Sample is
     (if R.Success then (True, R.Value) else (False, R.Fault));
   function Of_Result (R : Gvf_Plain.Result) return Sample is
     (if R.Success then (True, R.Value) else (False, R.Fault));
   function Of_Result (R : Step_Plain.Result) return Sample is
     (if R.Success then (True, R.Value) else (False, R.Fault));
   function Of_Result (R : Culvert_Plain.Result) return Sample is
     (if R.Success then (True, R.Value) else (False, R.Fault));

   generic
      with package P is new Ricemath_Fluid_Channel.Types (Real);
   function Build_Section (Kind : Shape_Kind; X : Vector) return P.Section;
   function Build_Section (Kind : Shape_Kind; X : Vector) return P.Section is
     (case Kind is
         when Rectangular => (P.Rectangular, X (1)),
         when Trapezoidal => (P.Trapezoidal, X (1), X (2)),
         when Triangular => (P.Triangular, X (1)),
         when Circular => (P.Circular, X (1)));

   generic
      with package P is new Ricemath_Fluid_Channel.Types (Real);
   function Build_Culvert_Of (Kind : Barrel_Kind; X : Vector) return P.Culvert;
   function Build_Culvert_Of (Kind : Barrel_Kind; X : Vector) return P.Culvert is
     (case Kind is
         when Circular_Barrel =>
           (Shape => (P.Circular_Barrel, X (1)), Length => X (2), N => X (3),
            Entrance_Loss => X (4)),
         when Box_Barrel =>
           (Shape => (P.Box_Barrel, X (1), X (2)), Length => X (3), N => X (4),
            Entrance_Loss => X (5)));

   function Build_Uniform is new Build_Section (Uniform_Plain.Shapes);
   function Build_Critical is new Build_Section (Critical_Plain.Shapes);
   function Build_Energy is new Build_Section (Energy_Plain.Shapes);
   function Build_Gvf is new Build_Section (Gvf_Plain.Shapes);
   function Build_Step is new Build_Section (Step_Plain.Gvf.Shapes);
   function Build_Culvert is new Build_Culvert_Of (Culvert_Plain.Shapes);

   function Count (Item : Measured_Section) return Positive is
     (if Item.Kind = Trapezoidal then 2 else 1);
   function Count (Item : Measured_Culvert) return Positive is
     (if Item.Kind = Box_Barrel then 5 else 4);

   function Slots_Of (Item : Measured_Section) return Slots is
     (case Item.Kind is
         when Rectangular => [Item.Width],
         when Trapezoidal => [Item.Bottom_Width, Item.Trap_Slope],
         when Triangular => [Item.Tri_Slope],
         when Circular => [Item.Diameter]);
   function Slots_Of (Item : Measured_Culvert) return Slots is
     (case Item.Kind is
         when Circular_Barrel =>
           [Item.Barrel_Diameter, Item.Length, Item.N, Item.Entrance_Loss],
         when Box_Barrel =>
           [Item.Span, Item.Rise, Item.Length, Item.N, Item.Entrance_Loss]);

   function Names_Of (Item : Measured_Section) return String is
     (case Item.Kind is
         when Rectangular => "width",
         when Trapezoidal => "bottom_width side_slope",
         when Triangular => "side_slope",
         when Circular => "diameter");
   function Names_Of (Item : Measured_Culvert) return String is
     (case Item.Kind is
         when Circular_Barrel => "diameter length n entrance_loss",
         when Box_Barrel => "span rise length n entrance_loss");

   --  The k-th word of a list of names that are separated by one space.
   function Name_At (List : String; K : Positive) return Text is
      First : Natural := List'First;
      Count : Positive := 1;
   begin
      for I in List'Range loop
         if List (I) = ' ' then
            if Count = K then
               return To_Text (List (First .. I - 1));
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return To_Text (List (First .. List'Last));
   end Name_At;

   function Run
     (Eval  : not null access function (X : Vector) return Sample;
      Item  : Slots;
      Names : String;
      Corr  : Correlation) return Result
   is
      N : constant Natural := Item'Length;
      X : Vector (1 .. N);
      G : Gradient_Array := [others => 0.0];
      Var : Real := 0.0;
      Out_Note : Unc.Note;
      Nominal : Sample;

      function At_Offset (I : Positive; Offset : Real) return Sample is
         Y : Vector := X;
      begin
         Y (I) := Y (I) + Offset;
         return Eval (Y);
      end At_Offset;

      function Valid_Correlation return Boolean is
      begin
         for I in 1 .. N loop
            for J in 1 .. N loop
               if (I = J and then Corr (I, J) /= 1.0) or else Corr (I, J) /= Corr (J, I)
                 or else not (abs Corr (I, J) <= 1.0)
               then
                  return False;
               end if;
            end loop;
         end loop;
         return True;
      end Valid_Correlation;

      --  Derivative at slot I; Done is False when no point near X (I) is in the domain.
      procedure Derivative (I : Positive; D : out Real; Done : out Boolean) is
         H : constant Real := 1.0E-3 * (if X (I) = 0.0 then 1.0 else abs X (I));
         Pa : constant Sample := At_Offset (I, H);
         Pb : constant Sample := At_Offset (I, -H);
      begin
         D := 0.0;
         Done := True;
         if Pa.Ok and then Pb.Ok then
            declare
               Qa : constant Sample := At_Offset (I, 0.5 * H);
               Qb : constant Sample := At_Offset (I, -0.5 * H);
            begin
               if Qa.Ok and then Qb.Ok then
                  D := (4.0 * (Qa.Value - Qb.Value) / H - (Pa.Value - Pb.Value) / (2.0 * H))
                    / 3.0;
                  return;
               end if;
            end;
         end if;
         declare
            Fa : constant Sample := At_Offset (I, 2.0 * H);
            Fb : constant Sample := At_Offset (I, -2.0 * H);
         begin
            if Pa.Ok and then Fa.Ok then
               D := (-3.0 * Nominal.Value + 4.0 * Pa.Value - Fa.Value) / (2.0 * H);
            elsif Pb.Ok and then Fb.Ok then
               D := (3.0 * Nominal.Value - 4.0 * Pb.Value + Fb.Value) / (2.0 * H);
            else
               Done := False;
            end if;
         end;
      end Derivative;
   begin
      if N > Max_Slots then
         return (False, Invalid_Input_Error ("inputs", "too many inputs"));
      end if;
      for I in 1 .. N loop
         X (I) := Item (Item'First + I - 1).Value;
         if not Math.Is_Finite (Item (I).Std_Dev) or else Item (I).Std_Dev < 0.0 then
            return (False, Invalid_Input_Error ("std_dev", "must be finite and at least 0"));
         end if;
      end loop;
      if Corr'Length (1) /= 0 then
         if Corr'Length (1) /= N or else Corr'Length (2) /= N then
            return (False, Invalid_Input_Error ("correlation", "wrong size"));
         end if;
         if not Valid_Correlation then
            return (False, Invalid_Input_Error
                      ("correlation", "symmetric, 1 on the diagonal"));
         end if;
      end if;
      Nominal := Eval (X);
      if not Nominal.Ok then
         return (False, Nominal.Fault);
      end if;
      for I in 1 .. N loop
         declare
            D : Real;
            Done : Boolean;
         begin
            Derivative (I, D, Done);
            if not Done then
               return (False, No_Value_Error ("no derivative inside the domain of an input"));
            end if;
            G (I) := D;
         end;
      end loop;
      for I in 1 .. N loop
         for J in 1 .. N loop
            Var := Var + G (I) * G (J) * Item (I).Std_Dev * Item (J).Std_Dev
              * (if Corr'Length (1) = 0 then (if I = J then 1.0 else 0.0) else Corr (I, J));
         end loop;
      end loop;
      if Var < 0.0 then
         Var := 0.0;
      end if;
      for I in 1 .. N loop
         if Out_Note.Kind = Unc.No_Note and then Item (I).Std_Dev > 0.0
           and then Item (I).Value - 2.0 * Item (I).Std_Dev < 0.0
         then
            Out_Note := (Unc.Near_Limit, Name_At (Names, I));
         end if;
      end loop;
      return (True, Nominal.Value, Math.Sqrt (Var), N, G, Out_Note);
   end Run;

   function Rectangular_Weir_Discharge
     (Width, Head, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Weir (Weir_Plain.Rectangular_Weir_Discharge (X (1), X (2), X (3), X (4))));
   begin
      return Run (Eval'Access, [Width, Head, Cd, G], "width head cd g", Corr);
   end Rectangular_Weir_Discharge;

   function V_Notch_Weir_Discharge
     (Angle, Head, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Weir (Weir_Plain.V_Notch_Weir_Discharge (X (1), X (2), X (3), X (4))));
   begin
      return Run (Eval'Access, [Angle, Head, Cd, G], "angle head cd g", Corr);
   end V_Notch_Weir_Discharge;

   function Broad_Crested_Weir_Discharge
     (Width, Head, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Weir (Weir_Plain.Broad_Crested_Weir_Discharge (X (1), X (2), X (3), X (4))));
   begin
      return Run (Eval'Access, [Width, Head, Cd, G], "width head cd g", Corr);
   end Broad_Crested_Weir_Discharge;

   function Rectangular_Weir_Head
     (Width, Discharge, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Weir (Weir_Plain.Rectangular_Weir_Head (X (1), X (2), X (3), X (4))));
   begin
      return Run (Eval'Access, [Width, Discharge, Cd, G], "width discharge cd g", Corr);
   end Rectangular_Weir_Head;

   function Trapezoidal_Weir_Discharge
     (Width, Side_Slope, Head, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Weir (Weir_Plain.Trapezoidal_Weir_Discharge (X (1), X (2), X (3), X (4), X (5))));
   begin
      return Run (Eval'Access,
        [Width, Side_Slope, Head, Cd, G],
        "width side_slope head cd g", Corr);
   end Trapezoidal_Weir_Discharge;

   function Trapezoidal_Weir_Head
     (Width, Side_Slope, Discharge, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Weir (Weir_Plain.Trapezoidal_Weir_Head (X (1), X (2), X (3), X (4), X (5))));
   begin
      return Run (Eval'Access,
        [Width, Side_Slope, Discharge, Cd, G],
        "width side_slope discharge cd g", Corr);
   end Trapezoidal_Weir_Head;

   function V_Notch_Weir_Head
     (Angle, Discharge, Cd, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Weir (Weir_Plain.V_Notch_Weir_Head (X (1), X (2), X (3), X (4))));
   begin
      return Run (Eval'Access, [Angle, Discharge, Cd, G], "angle discharge cd g", Corr);
   end V_Notch_Weir_Head;

   function Parabola_Area
     (C, Depth : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Parabola_Area (X (1), X (2))));
   begin
      return Run (Eval'Access, [C, Depth], "c depth", Corr);
   end Parabola_Area;

   function Parabola_Top_Width
     (C, Depth : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Parabola_Top_Width (X (1), X (2))));
   begin
      return Run (Eval'Access, [C, Depth], "c depth", Corr);
   end Parabola_Top_Width;

   function Parabola_Wetted_Perimeter
     (C, Depth : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Parabola_Wetted_Perimeter (X (1), X (2))));
   begin
      return Run (Eval'Access, [C, Depth], "c depth", Corr);
   end Parabola_Wetted_Perimeter;

   function Parabola_Hydraulic_Radius
     (C, Depth : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Parabola_Hydraulic_Radius (X (1), X (2))));
   begin
      return Run (Eval'Access, [C, Depth], "c depth", Corr);
   end Parabola_Hydraulic_Radius;

   function Shields_Parameter
     (Tau, Rho_S, Rho, D, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Shields_Parameter (X (1), X (2), X (3), X (4), X (5))));
   begin
      return Run (Eval'Access, [Tau, Rho_S, Rho, D, G], "tau rho_s rho d g", Corr);
   end Shields_Parameter;

   function Critical_Shear_Stress
     (Theta_C, Rho_S, Rho, D, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Critical_Shear_Stress (X (1), X (2), X (3), X (4), X (5))));
   begin
      return Run (Eval'Access, [Theta_C, Rho_S, Rho, D, G], "theta_c rho_s rho d g", Corr);
   end Critical_Shear_Stress;

   function Bedload_Mpm
     (Tau, Theta_C, Rho_S, Rho, D, G : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Bedload_Mpm (X (1), X (2), X (3), X (4), X (5), X (6))));
   begin
      return Run (Eval'Access, [Tau, Theta_C, Rho_S, Rho, D, G], "tau theta_c rho_s rho d g", Corr);
   end Bedload_Mpm;

   function Bedload_Eb
     (Tau, Theta_C, Rho_S, Rho, D, G, Viscosity : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Bedload_Eb
           (X (1), X (2), X (3), X (4), X (5), X (6), X (7))));
   begin
      return Run (Eval'Access,
        [Tau, Theta_C, Rho_S, Rho, D, G, Viscosity],
        "tau theta_c rho_s rho d g viscosity", Corr);
   end Bedload_Eb;

   function Compound_Flow_Area
     (Item : Measured_Compound; Depth : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Compound_Flow_Area
           ((X (1), X (2), X (3), X (4), X (5)), X (6))));
   begin
      return Run
        (Eval'Access,
         [Item.Bottom_Width, Item.Side_Slope, Item.Bank_Height, Item.Left_Width,
          Item.Right_Width, Depth],
         "bottom_width side_slope bank_height left_width right_width depth", Corr);
   end Compound_Flow_Area;

   function Compound_Wetted_Perimeter
     (Item : Measured_Compound; Depth : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Compound_Wetted_Perimeter
           ((X (1), X (2), X (3), X (4), X (5)), X (6))));
   begin
      return Run
        (Eval'Access,
         [Item.Bottom_Width, Item.Side_Slope, Item.Bank_Height, Item.Left_Width,
          Item.Right_Width, Depth],
         "bottom_width side_slope bank_height left_width right_width depth", Corr);
   end Compound_Wetted_Perimeter;

   function Compound_Top_Width
     (Item : Measured_Compound; Depth : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Compound_Top_Width
           ((X (1), X (2), X (3), X (4), X (5)), X (6))));
   begin
      return Run
        (Eval'Access,
         [Item.Bottom_Width, Item.Side_Slope, Item.Bank_Height, Item.Left_Width,
          Item.Right_Width, Depth],
         "bottom_width side_slope bank_height left_width right_width depth", Corr);
   end Compound_Top_Width;

   function Compound_Hydraulic_Radius
     (Item : Measured_Compound; Depth : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Compound_Hydraulic_Radius
           ((X (1), X (2), X (3), X (4), X (5)), X (6))));
   begin
      return Run
        (Eval'Access,
         [Item.Bottom_Width, Item.Side_Slope, Item.Bank_Height, Item.Left_Width,
          Item.Right_Width, Depth],
         "bottom_width side_slope bank_height left_width right_width depth", Corr);
   end Compound_Hydraulic_Radius;

   function Compound_Conveyance_Dcm
     (Item : Measured_Compound; Depth, N_Main, N_Plain, K : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Compound_Conveyance_Dcm
           ((X (1), X (2), X (3), X (4), X (5)), X (6), X (7), X (8), X (9))));
   begin
      return Run
        (Eval'Access,
         [Item.Bottom_Width, Item.Side_Slope, Item.Bank_Height, Item.Left_Width,
          Item.Right_Width, Depth, N_Main, N_Plain, K],
         "bottom_width side_slope bank_height left_width right_width depth n_main n_plain k", Corr);
   end Compound_Conveyance_Dcm;

   function Compound_Conveyance_Scm
     (Item : Measured_Compound; Depth, N_Main, N_Plain, K : Measured;
      Corr : Correlation := No_Correlation) return Result is
      function Eval (X : Vector) return Sample is
        (Of_Expansion (Expansion_Plain.Compound_Conveyance_Scm
           ((X (1), X (2), X (3), X (4), X (5)), X (6), X (7), X (8), X (9))));
   begin
      return Run
        (Eval'Access,
         [Item.Bottom_Width, Item.Side_Slope, Item.Bank_Height, Item.Left_Width,
          Item.Right_Width, Depth, N_Main, N_Plain, K],
         "bottom_width side_slope bank_height left_width right_width depth n_main n_plain k", Corr);
   end Compound_Conveyance_Scm;

   function Manning_Discharge
     (Item : Measured_Section; Depth, N, Slope, K : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Uniform_Plain.Manning_Discharge
              (Build_Uniform (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3), X (Cnt + 4))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, N, Slope, K],
                  Names_Of (Item) & " depth n slope k", Corr);
   end Manning_Discharge;

   function Chezy_Discharge
     (Item : Measured_Section; Depth, C, Slope : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Uniform_Plain.Chezy_Discharge
              (Build_Uniform (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, C, Slope],
                  Names_Of (Item) & " depth c slope", Corr);
   end Chezy_Discharge;

   function Critical_Slope
     (Item : Measured_Section; Discharge, N, K, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Uniform_Plain.Critical_Slope
              (Build_Uniform (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3), X (Cnt + 4))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Discharge, N, K, G],
                  Names_Of (Item) & " discharge n k g", Corr);
   end Critical_Slope;

   function Manning_Roughness
     (Item : Measured_Section; Depth, Discharge, Slope, K : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Uniform_Plain.Manning_Roughness
              (Build_Uniform (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3), X (Cnt + 4))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Discharge, Slope, K],
                  Names_Of (Item) & " depth discharge slope k", Corr);
   end Manning_Roughness;

   function Chezy_Coefficient
     (Item : Measured_Section; Depth, Discharge, Slope : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Uniform_Plain.Chezy_Coefficient
              (Build_Uniform (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Discharge, Slope],
                  Names_Of (Item) & " depth discharge slope", Corr);
   end Chezy_Coefficient;

   function Mean_Boundary_Shear_Stress
     (Item : Measured_Section; Depth, Slope, Density, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Uniform_Plain.Mean_Boundary_Shear_Stress
              (Build_Uniform (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3), X (Cnt + 4))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Slope, Density, G],
                  Names_Of (Item) & " depth slope density g", Corr);
   end Mean_Boundary_Shear_Stress;

   function Friction_Slope
     (Item : Measured_Section; Depth, Discharge, N, K : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Gvf_Plain.Friction_Slope
              (Build_Gvf (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3), X (Cnt + 4))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Discharge, N, K],
                  Names_Of (Item) & " depth discharge n k", Corr);
   end Friction_Slope;

   function Gvf_Slope
     (Item : Measured_Section; Depth, Discharge, N, Slope, K, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Gvf_Plain.Gvf_Slope
              (Build_Gvf (Kind, X),
               X (Cnt + 1), X (Cnt + 2), X (Cnt + 3),
               X (Cnt + 4), X (Cnt + 5), X (Cnt + 6))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Discharge, N, Slope, K, G],
                  Names_Of (Item) & " depth discharge n slope k g", Corr);
   end Gvf_Slope;

   function Standard_Step_Depth
     (Item : Measured_Section; Discharge, N, Slope, K, G, Depth, Dx : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Step_Plain.Standard_Step_Depth
              (Build_Step (Kind, X),
               X (Cnt + 1), X (Cnt + 2), X (Cnt + 3),
               X (Cnt + 4), X (Cnt + 5), X (Cnt + 6), X (Cnt + 7))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Discharge, N, Slope, K, G, Depth, Dx],
                  Names_Of (Item) & " discharge n slope k g depth dx", Corr);
   end Standard_Step_Depth;

   function Froude_Number
     (Item : Measured_Section; Depth, Discharge, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Critical_Plain.Froude_Number
              (Build_Critical (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Discharge, G],
                  Names_Of (Item) & " depth discharge g", Corr);
   end Froude_Number;

   function Specific_Energy
     (Item : Measured_Section; Depth, Discharge, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Energy_Plain.Specific_Energy
              (Build_Energy (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Discharge, G],
                  Names_Of (Item) & " depth discharge g", Corr);
   end Specific_Energy;

   function Alternate_Depth
     (Item : Measured_Section; Depth, Discharge, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Energy_Plain.Alternate_Depth
              (Build_Energy (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Discharge, G],
                  Names_Of (Item) & " depth discharge g", Corr);
   end Alternate_Depth;

   function Minimum_Specific_Energy
     (Item : Measured_Section; Discharge, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Energy_Plain.Minimum_Specific_Energy
              (Build_Energy (Kind, X), X (Cnt + 1), X (Cnt + 2))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Discharge, G],
                  Names_Of (Item) & " discharge g", Corr);
   end Minimum_Specific_Energy;

   function Energy_Discharge
     (Item : Measured_Section; Depth, Energy, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Energy_Plain.Energy_Discharge
              (Build_Energy (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Depth, Energy, G],
                  Names_Of (Item) & " depth energy g", Corr);
   end Energy_Discharge;

   function Max_Discharge_At_Energy
     (Item : Measured_Section; Energy, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Shape_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Energy_Plain.Max_Discharge_At_Energy
              (Build_Energy (Kind, X), X (Cnt + 1), X (Cnt + 2))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Energy, G],
                  Names_Of (Item) & " energy g", Corr);
   end Max_Discharge_At_Energy;

   function Culvert_Full_Flow_Loss
     (Item : Measured_Culvert; Discharge, K, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Barrel_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Culvert_Plain.Culvert_Full_Flow_Loss
              (Build_Culvert (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Discharge, K, G],
                  Names_Of (Item) & " discharge k g", Corr);
   end Culvert_Full_Flow_Loss;

   function Culvert_Full_Flow_Discharge
     (Item : Measured_Culvert; Loss, K, G : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Barrel_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Culvert_Plain.Culvert_Full_Flow_Discharge
              (Build_Culvert (Kind, X), X (Cnt + 1), X (Cnt + 2), X (Cnt + 3))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Loss, K, G],
                  Names_Of (Item) & " loss k g", Corr);
   end Culvert_Full_Flow_Discharge;

   function Culvert_Outlet_Control_Headwater
     (Item : Measured_Culvert; Discharge, K, G, Outlet_Depth, Slope : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Barrel_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Culvert_Plain.Culvert_Outlet_Control_Headwater
              (Build_Culvert (Kind, X),
               X (Cnt + 1), X (Cnt + 2), X (Cnt + 3),
               X (Cnt + 4), X (Cnt + 5))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Discharge, K, G, Outlet_Depth, Slope],
                  Names_Of (Item) & " discharge k g outlet_depth slope", Corr);
   end Culvert_Outlet_Control_Headwater;

   function Culvert_Outlet_Control_Discharge
     (Item : Measured_Culvert; Headwater, K, G, Outlet_Depth, Slope : Measured;
      Corr : Correlation := No_Correlation) return Result
   is
      Cnt : constant Positive := Count (Item);
      Kind : constant Barrel_Kind := Item.Kind;
      function Eval (X : Vector) return Sample is
        (Of_Result
           (Culvert_Plain.Culvert_Outlet_Control_Discharge
              (Build_Culvert (Kind, X),
               X (Cnt + 1), X (Cnt + 2), X (Cnt + 3),
               X (Cnt + 4), X (Cnt + 5))));
   begin
      return Run (Eval'Access, Slots_Of (Item) & Slots'[Headwater, K, G, Outlet_Depth, Slope],
                  Names_Of (Item) & " headwater k g outlet_depth slope", Corr);
   end Culvert_Outlet_Control_Discharge;

end Ricemath_Fluid_Channel.Measured_Forms;
