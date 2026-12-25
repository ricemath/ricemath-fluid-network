separate (Ricemath_Fluid_Network.Inp)
function Convert_Si
  (Units : Flow_Units; Tables : in out Inp_Tables) return Error_Status
is
   Len  : constant Real := Length_Factor (Units);
   Dia  : constant Real := Diameter_Factor (Units);
   Flow : constant Real := Flow_Unit_Factor (Units);
   Bad  : constant Error_Status :=
     (No_Value, Ricemath_Fluid_Network_Texts.Overflow_Reason'Access);
   procedure Scale (Item : in out Real; Factor : Real; Ok : in out Boolean);
   procedure Scale (Item : in out Real; Factor : Real; Ok : in out Boolean) is
   begin
      Item := Item * Factor;
      Ok := Ok and then Is_Finite (Item);
   exception
      when Constraint_Error =>
         Ok := False;
   end Scale;
   Ok   : Boolean := True;
begin
   for J of Tables.Junctions.all loop
      Scale (J.Elevation, Len, Ok);
      exit when not Ok;
      Scale (J.Demand, Flow, Ok);
      exit when not Ok;
   end loop;
   for R of Tables.Reservoirs.all loop
      exit when not Ok;
      Scale (R.Head, Len, Ok);
   end loop;
   for T of Tables.Tanks.all loop
      exit when not Ok;
      Scale (T.Elevation, Len, Ok);
      Scale (T.Init_Level, Len, Ok);
      Scale (T.Min_Level, Len, Ok);
      Scale (T.Max_Level, Len, Ok);
      Scale (T.Diameter, Len, Ok);
   end loop;
   for P of Tables.Pipes.all loop
      exit when not Ok;
      Scale (P.Length, Len, Ok);
      Scale (P.Diameter, Dia, Ok);
   end loop;
   return (if Ok then (Kind => Success) else Bad);
end Convert_Si;
