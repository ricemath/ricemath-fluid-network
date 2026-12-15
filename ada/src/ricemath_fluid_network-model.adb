with Ricemath_Fluid_Network.Checks;
with Ricemath_Fluid_Network_Texts;

package body Ricemath_Fluid_Network.Model
  with SPARK_Mode => Off
is
   --  Float checks must accept nonfinite values for validation.
   pragma Validity_Checks (Off);
   package C is new Ricemath_Fluid_Network.Checks;
   use Ricemath_Fluid_Network_Texts;
   function Bad
     (Name, Reason : not null Errors.Text_Access) return Error_Status
   is (Errors.Invalid_Input, Reason, Name);
   function Check (Item : Tank) return Error_Status is
   begin
      if not Is_Finite (Item.Elevation) then
         return Bad (Elevation_Name'Access, Finite_Reason'Access);
      elsif not C.Non_Negative (Item.Min_Level) then
         return Bad (Min_Level_Name'Access, Non_Negative_Reason'Access);
      elsif not Is_Finite (Item.Init_Level) then
         return Bad (Init_Level_Name'Access, Finite_Reason'Access);
      elsif Item.Init_Level < Item.Min_Level then
         return Bad (Init_Level_Name'Access, Min_Order_Reason'Access);
      elsif not Is_Finite (Item.Max_Level) then
         return Bad (Max_Level_Name'Access, Finite_Reason'Access);
      elsif Item.Max_Level < Item.Init_Level then
         return Bad (Max_Level_Name'Access, Init_Order_Reason'Access);
      elsif not C.Positive (Item.Diameter) then
         return Bad (Diameter_Name'Access, Positive_Reason'Access);
      end if;
      return (Kind => Errors.Success);
   end Check;
   function Nodes (Net : Network) return Natural
   is (Net.Junctions'Length + Net.Fixed'Length);
   function Check (Net : Network) return Error_Status is
      N : Natural;
   begin
      for J of Net.Junctions.all loop
         if not Is_Finite (J.Elevation) or else not Is_Finite (J.Demand) then
            return Bad (Junctions_Name'Access, Junctions_Reason'Access);
         end if;
      end loop;
      if Net.Fixed'Length = 0 then
         return Bad (Fixed_Name'Access, Fixed_Reason'Access);
      end if;
      for F of Net.Fixed.all loop
         if not Is_Finite (F.Head) then
            return Bad (Fixed_Name'Access, Fixed_Reason'Access);
         end if;
      end loop;
      N := Nodes (Net);
      if Net.Pipes'Length = 0 then
         return Bad (Pipes_Name'Access, Pipes_Reason'Access);
      end if;
      for P of Net.Pipes.all loop
         if P.Start >= N
           or else P.End_Node >= N
           or else P.Start = P.End_Node
           or else not C.Positive (P.Length)
           or else not C.Positive (P.Diameter)
           or else not C.Positive (P.Roughness)
           or else not C.Non_Negative (P.Minor_Loss)
         then
            return Bad (Pipes_Name'Access, Pipes_Reason'Access);
         end if;
      end loop;
      return (Kind => Errors.Success);
   end Check;
   function Standard return Options
   is ((Sqrt (Epsilon), 100));
   function Check (Item : Options) return Error_Status is
   begin
      if C.Positive (Item.Tolerance) and then Item.Max_Iterations > 0 then
         return (Kind => Errors.Success);
      end if;
      return Bad (Options_Name'Access, Options_Reason'Access);
   end Check;
   function Work_Len (Junctions, Pipes : Natural) return Natural
   is (Junctions * (Junctions + 1) + 2 * Pipes);
   function Check_Slices
     (Net : Network; Work, Heads, Flows : Real_Array) return Error_Status is
   begin
      if Work'Length < Work_Len (Net.Junctions'Length, Net.Pipes'Length) then
         return Bad (Work_Name'Access, Work_Reason'Access);
      elsif Heads'Length /= Net.Junctions'Length then
         return Bad (Heads_Name'Access, Heads_Reason'Access);
      elsif Flows'Length /= Net.Pipes'Length then
         return Bad (Flows_Name'Access, Flows_Reason'Access);
      end if;
      return (Kind => Errors.Success);
   end Check_Slices;
   function Area (D : Real) return Real
   is (Pi * D * D / Real (4.0));
end Ricemath_Fluid_Network.Model;
