generic
package Ricemath_Fluid_Network.Pump with SPARK_Mode => Off is
   --  Float arithmetic follows the Rust pump module. A curve is
   --  [h0, r, c]: shutoff head h0 in m, h = h0 - r q^c, q in m^3/s, q >= 0.
   type Points is array (0 .. 2) of Pair;
   --  One design point: [4 head / 3, head / flow / flow / 3, 2]. Flow in
   --  m^3/s, head in m. Invalid_Input: flow, then head (finite, > 0).
   --  No_Value: a result is not finite in Real.
   function Pump_Curve_One_Point (Flow, Head : Real) return Triple_Result;
   --  Points [(0, h0), (q1, h1), (q2, h2)] as (flow, head).
   --  c = ln_1p ((h1 - h2) / (h0 - h1)) / ln_1p ((q2 - q1) / q1);
   --  r = (h0 - h1) / q1^c. Invalid_Input points: a value not finite, the
   --  first flow not 0, 0 < q1 < q2 or h0 > h1 > h2 >= 0 false.
   --  No_Value: r or c not finite.
   function Pump_Curve_Three_Points (Item : Points) return Triple_Result;
   --  [h, dh/dq] at relative speed s: h = s^2 h0 - r s^(2-c) q^c and
   --  dh/dq = -c r s^(2-c) q^(c-1). Head in m, slope in m/(m^3/s).
   --  Invalid_Input in order: curve (h0 > 0, r >= 0, c > 0), speed (> 0),
   --  q (>= 0). No_Value: a result is not finite (slope at q = 0, c < 1).
   function Pump_Gain (Curve : Triple; Speed, Q : Real) return Pair_Result;
   --  [q, dq/dh]: the flow at head gain h, q in m^3/s. Invalid_Input in
   --  order: curve (h0, r, c > 0), speed (> 0), head (>= 0). No_Value: head
   --  at or above s^2 h0, or a result not finite.
   function Pump_Flow_At_Head
     (Curve : Triple; Speed, Head : Real) return Pair_Result;
end Ricemath_Fluid_Network.Pump;
