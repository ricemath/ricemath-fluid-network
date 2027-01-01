with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network.Darcy;
with Ricemath_Fluid_Network.Headloss;
with Ricemath_Fluid_Network.Manning;
with Ricemath_Fluid_Network.Minor;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Loss
  with SPARK_Mode => Off
is
   --  Floating point arithmetic follows the Rust pipe_loss composition.
   pragma Validity_Checks (Off);
   package Check is new Ricemath_Fluid_Network.Checks;
   package Dar is new Ricemath_Fluid_Network.Darcy;
   package Hw is new Ricemath_Fluid_Network.Headloss;
   package Man is new Ricemath_Fluid_Network.Manning;
   package Min is new Ricemath_Fluid_Network.Minor;
   use Ricemath_Fluid_Network_Texts;
   use type Errors.Status_Kind;

   function Pipe_Loss
     (Loss_Law : Law; Item : Pipe; Q : Real) return Pair_Result
   is
      Major, Fitting : Pair_Result;
   begin
      if Loss_Law.Kind = Darcy_Weisbach
        and then not Check.Positive (Loss_Law.Viscosity)
      then
         return Check.Invalid (Law_Name'Access, Positive_Reason'Access);
      elsif not Check.Positive (Item.Length)
        or else not Check.Positive (Item.Diameter)
        or else not Check.Positive (Item.Roughness)
      then
         return Check.Invalid (Pipe_Name'Access, Positive_Reason'Access);
      elsif not Check.Non_Negative (Item.Minor_Loss) then
         return Check.Invalid (Pipe_Name'Access, Non_Negative_Reason'Access);
      elsif not Is_Finite (Q) then
         return Check.Invalid (Q_Name'Access, Finite_Reason'Access);
      end if;
      Major :=
        (case Loss_Law.Kind is
           when Hazen_Williams =>
             Hw.Hazen_Williams_Loss
               (Q, Item.Length, Item.Diameter, Item.Roughness),
           when Darcy_Weisbach =>
             Dar.Darcy_Weisbach_Loss
               (Q,
                Item.Length,
                Item.Diameter,
                Item.Roughness,
                Loss_Law.Viscosity),
           when Chezy_Manning  =>
             Man.Manning_Loss (Q, Item.Length, Item.Diameter, Item.Roughness));
      if Major.Kind /= Errors.Success or else Item.Minor_Loss = Zero then
         return Major;
      end if;
      Fitting := Min.Minor_Loss (Q, Item.Diameter, Item.Minor_Loss);
      if Fitting.Kind /= Errors.Success then
         return Fitting;
      end if;
      return
        Check.Values
          ([Major.Value (0) + Fitting.Value (0),
            Major.Value (1) + Fitting.Value (1)]);
   exception
      when Constraint_Error =>
         return
           (Kind  => Errors.No_Value,
            Error => (Errors.No_Value, Overflow_Reason'Access));
   end Pipe_Loss;
end Ricemath_Fluid_Network.Loss;
