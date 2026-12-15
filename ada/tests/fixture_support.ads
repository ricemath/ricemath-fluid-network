with Ada.Containers.Indefinite_Vectors;
with Ricemath_Fluid_Network;

generic
   type Real is digits <>;
package Fixture_Support with SPARK_Mode => Off is
   --  Test support parses and compares floating point fixture values.
   package Model is new Ricemath_Fluid_Network (Real);
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Fixture_Row is record
      Line : Positive;
      Data : Fields.Vector;
   end record;
   package Row_Lists is new
     Ada.Containers.Indefinite_Vectors (Positive, Fixture_Row);
   type Fixture_Table is record
      Header : Fields.Vector;
      Rows   : Row_Lists.Vector;
   end record;
   Fixture_Error : exception;
   type Number_Kind is
     (Finite, Not_A_Number, Positive_Infinity, Negative_Infinity, Missing);
   type Numeric (Kind : Number_Kind := Finite) is record
      case Kind is
         when Finite =>
            Value : Long_Float;

         when others =>
            null;
      end case;
   end record;
   --  Nonfinite tokens stay tagged, so Ada validity checks remain enabled.
   function Number (Text : String; Line : Positive) return Numeric;
   function Split (Text : String; Separator : Character) return Fields.Vector;
   function Read (Path : String) return Fixture_Table;
   function Column (Table : Fixture_Table; Name : String) return Natural
   is (Table.Header.Find_Index (Name));
   type Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
      Worst                    : Long_Float := 0.0;
   end record;
   function Replay
     (Table    : Fixture_Table;
      Name     : String;
      Evaluate :
        not null access function
          (Row : Fixture_Row) return Model.Scalar_Result) return Report;
end Fixture_Support;
