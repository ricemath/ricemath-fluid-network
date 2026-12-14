package Ricemath_Fluid_Network_Errors
  with SPARK_Mode => On
is
   type Status_Kind is
     (Success, Invalid_Input, Singular, No_Convergence, No_Value, Parse);

   type Text_Access is access constant String;

   --  Text is borrowed from caller storage. It must outlive the error value.
   type Error_Status (Kind : Status_Kind := Success) is record
      case Kind is
         when Success =>
            null;

         when Invalid_Input | No_Value | Parse =>
            Reason : not null Text_Access;
            case Kind is
               when Invalid_Input =>
                  Name : not null Text_Access;

               when Parse =>
                  Line : Natural;

               when others =>
                  null;
            end case;

         when Singular =>
            Junction : Natural;

         when No_Convergence =>
            Iterations : Natural;
      end case;
   end record;

   function Decimal (Value : Natural) return String
   is (Natural'Image (Value) (2 .. Natural'Image (Value)'Last));

   --  The formatted text must fit in an Ada String.
   function Text (Error : Error_Status) return String

      is (case Error.Kind is
            when Success        => "",
            when Invalid_Input  =>
              "invalid input " & Error.Name.all & ": " & Error.Reason.all,
            when Singular       =>
              "singular: junction "
              & Decimal (Error.Junction)
              & " has no path to a fixed-head node",
            when No_Convergence =>
              "no convergence after "
              & Decimal (Error.Iterations)
              & " iterations",
            when No_Value       => "no value: " & Error.Reason.all,
            when Parse          =>
              "parse error at line "
              & Decimal (Error.Line)
              & ": "
              & Error.Reason.all)
   with
     Pre =>
       (case Error.Kind is
          when Invalid_Input =>
            Error.Reason'Length <= Natural'Last - 16
            and then Error.Name'Length
                     <= Natural'Last - 16 - Error.Reason'Length,
          when No_Value      => Error.Reason'Length <= Natural'Last - 10,
          when Parse         =>
            Error.Reason'Length <= Natural'Last - Natural'Width - 22,
          when others        => True);
end Ricemath_Fluid_Network_Errors;
