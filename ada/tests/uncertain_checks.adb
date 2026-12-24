with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Minor;
with Ricemath_Fluid_Network.Uncertain;

package body Uncertain_Checks
  with SPARK_Mode => Off
is
   --  Values are test numbers; expected results are the plain call.
   pragma Validity_Checks (Off);
   package Support is new Fixture_Support (Real);
   use Support.Model;
   use Support.Model.Errors;
   use AUnit.Assertions;
   package Plain is new Support.Model.Minor;
   package Unc is new Support.Model.Uncertain;
   use Unc;
   Tol : constant Real :=
     (if Real'Machine_Mantissa = 24 then 1.0E-4 else 1.0E-10);

   procedure Run is
      Ref       : constant Pair_Result := Plain.Minor_Loss (0.05, 0.2, 2.0);
      Exact_Out : constant Output_Result :=
        Minor_Loss (Exact (0.05), Exact (0.2), Exact (2.0));
      Mixed     : constant Output_Result :=
        Minor_Loss ((0.05, 0.001), Exact (0.2), Exact (2.0));
      Bad       : constant Output_Result :=
        Minor_Loss ((0.05, -1.0), Exact (0.2), Exact (2.0));
      Near      : constant Output_Result :=
        Minor_Loss (Exact (0.05), (0.2, 0.05), Exact (2.0));
      Linked    : constant Output_Result :=
        Minor_Loss
          ((0.05, 0.001),
           (0.2, 0.001),
           Exact (2.0),
           [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      Free      : constant Output_Result :=
        Minor_Loss ((0.05, 0.001), (0.2, 0.001), Exact (2.0));
      Raised    : Boolean := False;
   begin
      --  Given exact inputs, when measured, then value equals the plain call
      --  and the standard deviation is zero.
      Assert
        (Exact_Out.Kind = Success
         and then Value (Exact_Out.Value (0)) = Ref.Value (0)
         and then Value (Exact_Out.Value (1)) = Ref.Value (1)
         and then Std_Dev (Exact_Out.Value (0)) = 0.0
         and then Note (Exact_Out.Value (0)) = None,
         "exact inputs");
      --  Given one uncertain flow, then s = |dh/dq| sigma.
      Assert
        (Mixed.Kind = Success
         and then abs (Std_Dev (Mixed.Value (0)) - Ref.Value (1) * 0.001)
                  <= Tol * Ref.Value (1),
         "flow deviation");
      --  Given a negative deviation, then the error names std_dev.
      Assert
        (Bad.Kind = Invalid_Input and then Bad.Error.Name.all = "std_dev",
         "bad std_dev");
      --  Given a diameter interval that crosses zero, then near_limit.
      Assert
        (Near.Kind = Success
         and then Note (Near.Value (0)) = Near_Limit
         and then Input_Position (Near.Value (0)) = 2
         and then Image (Near.Value (0)) = "near_limit: input 2",
         "near limit");
      --  Given full correlation, then the covariance terms are used.
      Assert
        (Linked.Kind = Success
         and then Free.Kind = Success
         and then Std_Dev (Linked.Value (0)) /= Std_Dev (Free.Value (0)),
         "correlation used");
      --  Given an unavailable output, then reading its value raises.
      begin
         if Value (Unavailable_Output (1)) = 0.0 then
            null;
         end if;
      exception
         when Binding_Error =>
            Raised := True;
      end;
      Assert (Raised, "binding error");
      Assert
        (Image (Unavailable_Output (1)) = "unavailable: input 1",
         "unavailable image");
   end Run;
end Uncertain_Checks;
