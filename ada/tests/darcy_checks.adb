with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Darcy;
with Ricemath_Fluid_Network.Law_Variants;

package body Darcy_Checks
  with SPARK_Mode => Off
is
   --  Replay and property checks use both float precisions.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support;
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Fric is new Support.Model.Darcy;
   package Variants is new Support.Model.Law_Variants;
   Is_F32      : constant Boolean := Real'Machine_Mantissa = 24;
   Values_Path : constant String :=
     (if Is_F32 then "values_f32.tsv" else "values.tsv");
   Cole_Path   : constant String :=
     (if Is_F32 then "colebrook_f32.tsv" else "colebrook.tsv");
   Expl_Path   : constant String :=
     (if Is_F32 then "friction_explicit_f32.tsv" else "friction_explicit.tsv");
   Values      : constant Fixture_Table :=
     Read ("tests/fixtures/" & Values_Path);
   Cole        : constant Fixture_Table := Read ("tests/data/" & Cole_Path);
   Explicit    : constant Fixture_Table := Read ("tests/data/" & Expl_Path);
   function Twice (X : Real) return Real
   is (X + X);
   Inf         : constant Real := Twice (Real'Last);
   Nan         : constant Real := Inf - Inf;
   function Value (Text : String; Line : Positive) return Real;
   function Value (Text : String; Line : Positive) return Real is
      Item : constant Numeric := Number (Text, Line);
   begin
      return
        (case Item.Kind is
           when Finite            => Real (Item.Value),
           when Not_A_Number      => Nan,
           when Positive_Infinity => Inf,
           when Negative_Infinity => -Inf,
           when Missing           => 0.0);
   end Value;
   function Pick
     (Item : Pair_Result; Entry_Index : Natural) return Scalar_Result;
   function Pick
     (Item : Pair_Result; Entry_Index : Natural) return Scalar_Result
   is (case Item.Kind is
         when Success        => (Success, Item.Value (Entry_Index)),
         when Invalid_Input  => (Invalid_Input, Item.Error),
         when No_Value       => (No_Value, Item.Error),
         when No_Convergence => (No_Convergence, Item.Error),
         when others         => raise Program_Error);
   function Evaluate (Row : Fixture_Row) return Scalar_Result;
   function Evaluate (Row : Fixture_Row) return Scalar_Result is
      A    : constant Fields.Vector := Split (Row.Data (2), ',');
      function V (I : Positive) return Real
      is (Value (A (I), Row.Line));
      Name : constant String := Row.Data (1);
   begin
      if Name = "reynolds" then
         return Fric.Reynolds (V (1), V (2), V (3));
      elsif Name = "darcy_friction_factor" then
         return Fric.Darcy_Friction_Factor (V (1), V (2));
      elsif Name = "darcy_weisbach_loss" then
         return
           Pick
             (Fric.Darcy_Weisbach_Loss (V (2), V (3), V (4), V (5), V (6)),
              Natural (V (1)));
      elsif Name = "colebrook_friction_factor" then
         return
           Pick
             (Fric.Colebrook_Friction_Factor (V (2), V (3)), Natural (V (1)));
      elsif Name = "churchill_friction_factor" then
         return Fric.Churchill_Friction_Factor (V (1), V (2));
      end if;
      return Fric.Haaland_Friction_Factor (V (1), V (2));
   end Evaluate;
   procedure Near (A, B : Real);
   procedure Near (A, B : Real) is
   begin
      Assert
        (abs (A - B)
         <= 64.0 * Epsilon * Real'Max (abs A, Real'Max (abs B, Min_Positive)),
         "relative bound");
   end Near;
   procedure Bad (Item : Scalar_Result; Name : String);
   procedure Bad (Item : Scalar_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "invalid input " & Name);
   end Bad;
   procedure Bad (Item : Pair_Result; Name : String);
   procedure Bad (Item : Pair_Result; Name : String) is
   begin
      Assert
        (Item.Kind = Invalid_Input and then Item.Error.Name.all = Name,
         "invalid input " & Name);
   end Bad;
   procedure Properties;
   procedure Properties is
      Plus, Minus, Laminar, Dw : Pair_Result;
      Factor                   : Scalar_Result;
   begin
      --  Given Re = 1000, then the laminar factor is 0.064.
      Factor := Fric.Darcy_Friction_Factor (1000.0, 0.0);
      Near (Factor.Value, 0.064);
      --  Given q and -q, then the CW loss is odd and the slope is even.
      for Q of Real_Array'[0.1, 0.5, 2.0] loop
         Plus :=
           Variants.Darcy_Weisbach_Loss_Cw (Q, 500.0, 0.3, 1.0E-4, 1.0E-6);
         Minus :=
           Variants.Darcy_Weisbach_Loss_Cw (-Q, 500.0, 0.3, 1.0E-4, 1.0E-6);
         Assert (Plus.Kind = Success, "cw success");
         Assert (Minus.Value = [-Plus.Value (0), Plus.Value (1)], "cw odd");
         Assert (Plus.Value (0) > 0.0, "cw positive");
      end loop;
      --  Given laminar flow, then CW and Swamee-Jain losses are equal.
      Laminar :=
        Variants.Darcy_Weisbach_Loss_Cw (1.0E-5, 80.0, 0.2, 1.0E-4, 1.0E-6);
      Dw := Fric.Darcy_Weisbach_Loss (1.0E-5, 80.0, 0.2, 1.0E-4, 1.0E-6);
      Assert (Laminar.Value = Dw.Value, "laminar equal");
      --  Given a turbulent flow, then CW and Swamee-Jain are within 5 %.
      Laminar :=
        Variants.Darcy_Weisbach_Loss_Cw (0.1, 500.0, 0.3, 1.0E-4, 1.0E-6);
      Dw := Fric.Darcy_Weisbach_Loss (0.1, 500.0, 0.3, 1.0E-4, 1.0E-6);
      Assert
        (abs (Laminar.Value (0) - Dw.Value (0)) < 0.05 * Dw.Value (0),
         "cw near sj");
   end Properties;
   procedure Errors_Check;
   procedure Errors_Check is
      R : Pair_Result;
   begin
      Bad (Fric.Reynolds (Nan, 0.1, 1.0E-6), "q");
      Bad (Fric.Reynolds (1.0, 0.0, 1.0E-6), "diameter");
      Bad (Fric.Reynolds (1.0, 0.1, 0.0), "viscosity");
      Bad (Fric.Darcy_Friction_Factor (0.0, 0.0), "re");
      Bad (Fric.Darcy_Friction_Factor (1.0E5, -1.0E-4), "rel_roughness");
      Bad (Fric.Darcy_Weisbach_Loss (Nan, 1.0, 0.1, 0.0, 1.0E-6), "q");
      Bad
        (Fric.Darcy_Weisbach_Loss (1.0, 1.0, 0.1, -1.0, 1.0E-6), "roughness");
      Bad (Fric.Colebrook_Friction_Factor (3999.0, 0.0), "re");
      Bad (Fric.Colebrook_Friction_Factor (5000.0, 2.0), "rel_roughness");
      Bad (Fric.Churchill_Friction_Factor (0.0, 0.0), "re");
      Bad (Fric.Churchill_Friction_Factor (5000.0, 1.5), "rel_roughness");
      Bad (Fric.Haaland_Friction_Factor (Inf, 0.0), "re");
      Bad (Fric.Haaland_Friction_Factor (5000.0, -0.1), "rel_roughness");
      Bad
        (Variants.Darcy_Weisbach_Loss_Cw (1.0, 1.0, 1.0, 0.0, 0.0),
         "viscosity");
      Bad
        (Variants.Darcy_Weisbach_Loss_Cw (1.0, 0.0, 1.0, 0.0, 1.0), "length");
      R := Variants.Darcy_Weisbach_Loss_Cw (Nan, 1.0, 1.0, 0.0, 1.0);
      Bad (R, "q");
   end Errors_Check;
   procedure Run is
      Count : Natural;
   begin
      --  Given fixture rows, when replayed, then O/X/P bounds
      --  and error kinds and names match.
      Count := Replay (Values, "reynolds", Evaluate'Access);
      Assert (Count > 0, "reynolds rows");
      Count := Replay (Values, "darcy_friction_factor", Evaluate'Access);
      Assert (Count > 0, "friction rows");
      Count := Replay (Values, "darcy_weisbach_loss", Evaluate'Access);
      Assert (Count > 0, "loss rows");
      Count := Replay (Cole, "colebrook_friction_factor", Evaluate'Access);
      Assert (Count > 0, "colebrook rows");
      Count := Replay (Explicit, "churchill_friction_factor", Evaluate'Access);
      Assert (Count > 0, "churchill rows");
      Count := Replay (Explicit, "haaland_friction_factor", Evaluate'Access);
      Assert (Count > 0, "haaland rows");
      Properties;
      Errors_Check;
   end Run;
end Darcy_Checks;
