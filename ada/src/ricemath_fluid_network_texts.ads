package Ricemath_Fluid_Network_Texts
  with SPARK_Mode => On, Pure
is
   Code_Name           : aliased constant String := "code";
   Header_Reason       : aliased constant String := "bad section header";
   Before_Reason       : aliased constant String := "data before section";
   Few_Reason          : aliased constant String := "too few fields";
   Number_Reason       : aliased constant String := "bad number";
   Option_Reason       : aliased constant String := "unknown option value";
   Status_Reason       : aliased constant String := "bad status";
   Node_Reason_Unknown : aliased constant String := "unknown node";
   Unit_Reason         : aliased constant String := "unknown time unit";
   Short_Reason        : aliased constant String := "too short";
   Keyword_Reason      : aliased constant String := "unknown keyword";
   Valve_Reason        : aliased constant String := "unknown valve type";
   Slice_Reason        : aliased constant String := "incorrect slice";
   Tables_Name         : aliased constant String := "tables";
   Std_Dev_Name        : aliased constant String := "std_dev";
   Out_Name            : aliased constant String := "out";
   --  Library-level error strings can be used by every generic instance.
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
   Elevation_Name      : aliased constant String := "elevation";
   Min_Level_Name      : aliased constant String := "min_level";
   Init_Level_Name     : aliased constant String := "init_level";
   Max_Level_Name      : aliased constant String := "max_level";
   Length_Name         : aliased constant String := "length";
   C_Name              : aliased constant String := "c";
   Law_Name            : aliased constant String := "law";
   Pipe_Name           : aliased constant String := "pipe";
   Q_Name              : aliased constant String := "q";
   N_Name              : aliased constant String := "n";
   K_Name              : aliased constant String := "k";
   Diameter_Name       : aliased constant String := "diameter";
   Junctions_Name      : aliased constant String := "junctions";
   Fixed_Name          : aliased constant String := "fixed";
   Pipes_Name          : aliased constant String := "pipes";
   Options_Name        : aliased constant String := "options";
   Work_Name           : aliased constant String := "work";
   Heads_Name          : aliased constant String := "heads";
   Flows_Name          : aliased constant String := "flows";
   Min_Order_Reason    : aliased constant String :=
     "must not be less than min_level";
   Init_Order_Reason   : aliased constant String :=
     "must not be less than init_level";
   Junctions_Reason    : aliased constant String :=
     "elevation and demand must be finite";
   Fixed_Reason        : aliased constant String :=
     "must hold at least one node, each with a finite head";
   Pipes_Reason        : aliased constant String :=
     "must hold at least one pipe; nodes in range and different; "
     & "length, diameter, roughness > 0; minor_loss >= 0";
   Options_Reason      : aliased constant String :=
     "tolerance must be finite and > 0, max_iterations >= 1";
   Work_Reason         : aliased constant String :=
     "must hold at least work_len values";
   Heads_Reason        : aliased constant String :=
     "must hold one value per junction";
   Flows_Reason        : aliased constant String :=
     "must hold one value per pipe";
   Flow_Name           : aliased constant String := "flow";
   Head_Name           : aliased constant String := "head";
   Points_Name         : aliased constant String := "points";
   Curve_Name          : aliased constant String := "curve";
   Speed_Name          : aliased constant String := "speed";
   Level_Name          : aliased constant String := "level";
   Volume_Name         : aliased constant String := "volume";
   Inflow_Name         : aliased constant String := "inflow";
   Dt_Name             : aliased constant String := "dt";
   Event_Name          : aliased constant String := "event";
   Factors_Name        : aliased constant String := "factors";
   Step_Name           : aliased constant String := "step";
   Time_Name           : aliased constant String := "time";
   Points_Reason       : aliased constant String :=
     "must be (0, h0), (q1, h1), (q2, h2) with 0 < q1 < q2 "
     & "and h0 > h1 > h2 >= 0";
   Level_Reason        : aliased constant String :=
     "must be finite and in [min_level, max_level]";
   Factors_Reason      : aliased constant String :=
     "must hold at least one value, each finite and not less than 0";
   Short_Curve_Reason  : aliased constant String :=
     "must contain at least two points";
   Increase_Reason     : aliased constant String :=
     "coordinates must strictly increase";
   Within_Reason       : aliased constant String := "must be within the curve";
   Shutoff_Reason      : aliased constant String :=
     "head is at or above pump shutoff";
   Simple_Name         : aliased constant String := "simple";
   Rules_Name          : aliased constant String := "rules";
   Links_Name          : aliased constant String := "links";
   Previous_Name       : aliased constant String := "previous";
   Link_Reason         : aliased constant String := "link does not exist";
   Node_Reason         : aliased constant String :=
     "node does not exist, or has no pressure";
   Premise_Reason      : aliased constant String := "a rule needs a premise";
   Head_Count_Reason   : aliased constant String :=
     "one head per junction is needed";
   Link_Count_Reason   : aliased constant String :=
     "one state per link is needed";
   C0_Name             : aliased constant String := "c0";
   Kw_Name             : aliased constant String := "kw";
   Kf_Name             : aliased constant String := "kf";
   Radius_Name         : aliased constant String := "radius";
   Conc_Name           : aliased constant String := "conc";
   C_In_Name           : aliased constant String := "c_in";
   Outflow_Name        : aliased constant String := "outflow";
   Travel_Time_Name    : aliased constant String := "travel_time";
   Total_Inflow_Name   : aliased constant String := "total inflow";
   End_Volume_Name     : aliased constant String := "end volume";
   Segment_Volume_Name : aliased constant String := "segment volume";
   Segment_Conc_Name   : aliased constant String := "segment conc";
   Out_Volume_Name     : aliased constant String := "outflow volume";
   Volumes_Name        : aliased constant String := "volumes";
   Mix_Length_Reason   : aliased constant String :=
     "length differs from concs or is zero";
   Seg_Length_Reason   : aliased constant String :=
     "length differs from concs";
   Exceeds_Reason      : aliased constant String := "exceeds the tank volume";
   --  Error strings of the sparse solver.
   Row_Ptr_Name        : aliased constant String := "row_ptr";
   Col_Name            : aliased constant String := "col";
   Val_Name            : aliased constant String := "val";
   X_Name              : aliased constant String := "x";
   Row_Ptr_Reason      : aliased constant String :=
     "n + 1 values, from 0, not decreasing";
   Col_Reason          : aliased constant String :=
     "row_ptr[n] columns, each below n";
   Val_Reason          : aliased constant String :=
     "row_ptr[n] finite values, positive diagonals";
   X_Reason            : aliased constant String :=
     "n finite values; work 4 n; tol > 0; max_iter >= 1";
   Re_Name             : aliased constant String := "re";
   Rel_Name            : aliased constant String := "rel_roughness";
   Rough_Name          : aliased constant String := "roughness";
   Visc_Name           : aliased constant String := "viscosity";
   Re_Reason           : aliased constant String :=
     "must be finite and at least 4000";
   Unit_Range_Reason   : aliased constant String :=
     "must be finite and in [0, 1]";
   Haaland_Reason      : aliased constant String :=
     "Haaland inverse square root must be positive";
   --  The Eps error texts, at library level for the same reason.
   Tanks_Name          : aliased constant String := "tanks";
   Pattern_Name        : aliased constant String := "pattern";
   Hydraulic_Name      : aliased constant String := "hydraulic_step";
   Pattern_Step_Nm     : aliased constant String := "pattern_step";
   Steps_Name          : aliased constant String := "steps";
   Levels_Name         : aliased constant String := "levels";
   Tanks_Reason        : aliased constant String :=
     "each tank must pass Tank::check";
   Network_Junction    : aliased constant String :=
     "elevation and demand must be finite";
   Network_Fixed       : aliased constant String :=
     "needs a node, each with a finite head";
   Network_Pipes       : aliased constant String :=
     "needs a pipe, each with valid fields";
   Pattern_Reason      : aliased constant String :=
     "needs values, finite and not below 0";
   Steps_Reason        : aliased constant String := "must be at least 1";
   Length_Reason       : aliased constant String := "wrong length";
   Curves_Name         : aliased constant String := "curves";
   Curves_Reason       : aliased constant String :=
     "needs one per tank, empty or valid over its level limits";
end Ricemath_Fluid_Network_Texts;
