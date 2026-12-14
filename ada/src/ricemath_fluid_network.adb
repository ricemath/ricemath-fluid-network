package body Ricemath_Fluid_Network
  with SPARK_Mode => On
is
   package body Errors
     with SPARK_Mode => On
   is
      function Decimal (Value : Natural) return String
      with Post => Decimal'Result'Length <= Natural'Width;
      function Decimal (Value : Natural) return String is
         Image : constant String := Natural'Image (Value);
      begin
         return Image (Image'First + 1 .. Image'Last);
      end Decimal;

      function Text (Error : Error_Status) return String is
      begin
         case Error.Kind is
            when Success        =>
               return "";

            when Invalid_Input  =>
               return
                 "invalid input " & Error.Name.all & ": " & Error.Reason.all;

            when Singular       =>
               return
                 "singular: junction "
                 & Decimal (Error.Junction)
                 & " has no path to a fixed-head node";

            when No_Convergence =>
               return
                 "no convergence after "
                 & Decimal (Error.Iterations)
                 & " iterations";

            when No_Value       =>
               return "no value: " & Error.Reason.all;

            when Parse          =>
               return
                 "parse error at line "
                 & Decimal (Error.Line)
                 & ": "
                 & Error.Reason.all;
         end case;
      end Text;
   end Errors;
end Ricemath_Fluid_Network;
