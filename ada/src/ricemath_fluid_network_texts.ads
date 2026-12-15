package Ricemath_Fluid_Network_Texts
  with SPARK_Mode => On, Pure
is
   --  Argument names and reasons of the Rust errors. They live at library
   --  level so that an error value can point to them in any instance.
   Positive_Reason     : aliased constant String :=
     "must be finite and greater than 0";
   Non_Negative_Reason : aliased constant String :=
     "must be finite and not less than 0";
   Finite_Reason       : aliased constant String := "must be finite";
   Overflow_Reason     : aliased constant String :=
     "a result is not a finite value of the type";
   Order_Reason        : aliased constant String :=
     "must be greater than p_min";
   Matrix_Reason       : aliased constant String :=
     "must hold at least n * n values";
   Coefficient_Name    : aliased constant String := "coefficient";
   Exponent_Name       : aliased constant String := "exponent";
   Pressure_Name       : aliased constant String := "pressure";
   Required_Name       : aliased constant String := "required";
   P_Min_Name          : aliased constant String := "p_min";
   P_Required_Name     : aliased constant String := "p_required";
   Matrix_Name         : aliased constant String := "a";
end Ricemath_Fluid_Network_Texts;
