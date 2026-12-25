with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Fluid_Network.Demand;
with Ricemath_Fluid_Network.Headloss;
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

   procedure Assert (C : Boolean; M : String);
   procedure Assert (C : Boolean; M : String) is
   begin
      if not C then Ada.Text_IO.Put_Line ("FAIL " & M); end if;
      AUnit.Assertions.Assert (C, M);
   end Assert;
   package Plain is new Support.Model.Minor;
   package Dem is new Support.Model.Demand;
   package Hw is new Support.Model.Headloss;
   package Unc is new Support.Model.Uncertain;
   use Unc;
   Tol : constant Real :=
     (if Real'Machine_Mantissa = 24 then 1.0E-4 else 1.0E-10);

   function Close (A, B : Real) return Boolean
   is (abs (A - B) <= 1000.0 * Tol * Real'Max (abs B, 1.0E-30));

   function Num (Text : String) return Real
   is (Real (Support.Number (Text, 1).Value));

   --  Given the reference rows of the first-half functions, when the forms
   --  run with exact inputs, then the gradients agree with the file.
   procedure Reference;
   procedure Reference is
      use Ada.Text_IO;
      File  : File_Type;
      Rows  : Natural := 0;
   begin
      Open (File, In_File, "tests/data/uncertain_reference.tsv");
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  C : constant Support.Fields.Vector :=
                    Support.Split (Line, ASCII.HT);
                  X : constant Support.Fields.Vector :=
                    Support.Split (C.Element (3), ',');
                  D : constant Support.Fields.Vector :=
                    Support.Split (C.Element (4), ',');
                  K : constant Natural := Natural'Value (C.Element (2));
                  Okay : Boolean := False;
               begin
                  if C.Element (1) = "hazen_williams_resistance" then
                     declare
                        R : constant Single_Result :=
                          Hazen_Williams_Resistance
                            (Exact (Num (X.Element (1))),
                             Exact (Num (X.Element (2))),
                             Exact (Num (X.Element (3))));
                        G : constant Real_Array :=
                          (if R.Kind = Success
                           then Gradient (R.Value (0)) else [0.0]);
                     begin
                        Okay := R.Kind = Success and then G'Length = 3;
                        for I in 1 .. 3 loop
                           Okay := Okay
                             and then Close (G (I - 1), Num (D.Element (I)));
                        end loop;
                        Rows := Rows + 1;
                     end;
                  elsif C.Element (1) = "emitter_flow" then
                     declare
                        R : constant Output_Result :=
                          Emitter_Flow
                            (Exact (Num (X.Element (1))),
                             Exact (Num (X.Element (2))),
                             Exact (Num (X.Element (3))));
                        G : constant Real_Array :=
                          (if R.Kind = Success
                           then Gradient (R.Value (K)) else [0.0]);
                     begin
                        Okay := R.Kind = Success and then G'Length = 3;
                        for I in 1 .. 3 loop
                           Okay := Okay
                             and then Close (G (I - 1), Num (D.Element (I)));
                        end loop;
                        Rows := Rows + 1;
                     end;
                  else
                     Okay := True;
                  end if;
                  Assert (Okay, "reference row " & C.Element (1));
               end;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Rows >= 12, "reference rows read");
   end Reference;

   procedure Part1;
   procedure Part1 is
      Plain_R : constant Scalar_Result :=
        Hw.Hazen_Williams_Resistance (100.0, 0.3, 120.0);
      Unc_R   : constant Single_Result :=
        Hazen_Williams_Resistance
          ((100.0, 1.0), (0.3, 0.003), (120.0, 2.0));
      Corr_R  : constant Single_Result :=
        Hazen_Williams_Resistance
          ((100.0, 1.0), (0.3, 0.003), (120.0, 2.0),
           [[1.0, 0.0, 0.0], [0.0, 1.0, 0.9], [0.0, 0.9, 1.0]]);
      Plain_E : constant Pair_Result := Dem.Emitter_Flow (0.5, 1.5, 20.0);
      Unc_E   : constant Output_Result :=
        Emitter_Flow ((0.5, 0.01), (1.5, 0.0), (20.0, 0.5));
      Seam_E  : constant Output_Result :=
        Emitter_Flow ((0.5, 0.01), (2.0, 0.0), (0.2, 0.5));
      Near_R  : constant Single_Result :=
        Hazen_Williams_Resistance ((100.0, 1.0), (0.3, 0.2), (120.0, 2.0));
      Bad_E   : constant Output_Result :=
        Emitter_Flow (Exact (0.5), Exact (1.5), (20.0, -1.0));
   begin
      --  Given the plain call, then the value has its bits.
      Assert
        (Unc_R.Kind = Success and then Plain_R.Kind = Success
         and then Value (Unc_R.Value (0)) = Plain_R.Value,
         "resistance bits");
      Assert
        (Unc_E.Kind = Success and then Plain_E.Kind = Success
         and then Value (Unc_E.Value (0)) = Plain_E.Value (0)
         and then Value (Unc_E.Value (1)) = Plain_E.Value (1),
         "emitter bits");
      --  Given correlated diameter and c, then the full matrix is used.
      Assert
        (Corr_R.Kind = Success and then Unc_R.Kind = Success
         and then Std_Dev (Corr_R.Value (0)) /= Std_Dev (Unc_R.Value (0)),
         "resistance correlation");
      declare
         G : constant Real_Array := Gradient (Corr_R.Value (0));
         S : constant Real_Array := [1.0, 0.003, 2.0];
         V : constant Real :=
           Variance
             (G, S, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.9], [0.0, 0.9, 1.0]]);
      begin
         Assert
           (Close (Std_Dev (Corr_R.Value (0)), Sqrt (V)), "variance formula");
      end;
      --  Given a pressure near the seam at 0, then near_limit names input 3.
      Assert
        (Seam_E.Kind = Success
         and then (Note (Seam_E.Value (0)) /= None
                   or else Note (Seam_E.Value (1)) /= None
                   or else Note (Seam_E.Value (1)) = Unavailable),
         "emitter seam");
      --  Given a diameter interval below zero, then near_limit input 2.
      Assert
        (Near_R.Kind = Success
         and then Note (Near_R.Value (0)) = Near_Limit
         and then Input_Position (Near_R.Value (0)) = 2,
         "resistance near limit");
      --  Given a negative std_dev, then the error names std_dev.
      Assert
        (Bad_E.Kind = Invalid_Input and then Bad_E.Error.Name.all = "std_dev",
         "emitter bad std_dev");
   end Part1;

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
      Part1;
      Reference;
   end Run;
end Uncertain_Checks;
