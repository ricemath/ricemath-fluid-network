**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

# ricemath_fluid_network for Ada

## In plain words

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library gives you the head loss of a pipe, the head of a pump, the flow of an emitter and the level of a tank. I <<cut 131 chars by kit>>

## Install

With Alire, add the crate to your project:

```text
alr with ricemath_fluid_network
```

From a clone of the repository:

```text
git clone https://github.com/ricemath/ricemath-fluid-network
cd ricemath-fluid-network/ada
alr build
```

Without Alire, build the project file `ada/ricemath_fluid_network.gpr` with `gprbuild -P ricemath_fluid_network.gpr`, and use `with "ricemath_fluid_network.gpr";` in your own project file.

## Use

The root package is generic. Give it a floating point type (`Float` or `Long_Float`). Then make an instance of each child package that you need:

```ada
package Fluid is new Ricemath_Fluid_Network (Long_Float);
package Loss is new Fluid.Headloss;
```

Head and head loss are in m. Flow is in m^3/s. Length and diameter are in m. Time is in s. A function that can fail returns a result record. Its `Kind` is `Success` or an error kind. Read `Value` on success and `Error` otherwise. `Fluid.Tex <<cut 163 chars by kit>>

The errors are `Invalid_Input` (the input breaks a limit), `Singular` (a junction has no path to a fixed-head node), `No_Convergence`, `No_Value` (a result is not a finite number) and `Parse` (a bad network file).

## Functions

### Hazen_Williams_Loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

**Package:** `Ricemath_Fluid_Network.Headloss`

**Ada call:**

```ada
function Hazen_Williams_Loss (Q, Length, Diameter, C : Real) return Pair_Result;
```

**Units and limits:** `Q` in m^3/s, `Length` and `Diameter` in m, `C` is the roughness number (no unit). Length, diameter and C must be finite and greater than 0.

**Result:** `Pair_Result`: head loss `h` in m and the slope `dh/dq` in m per (m^3/s). The sign of `h` is the sign of `Q`.

**Errors:** `Invalid_Input` for a `Q` that is not finite, then for length, diameter and C in this order. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Loss.Hazen_Williams_Loss (0.05, 100.0, 0.2, 130.0);
```

### Hazen_Williams_Resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

**Package:** `Ricemath_Fluid_Network.Headloss`

**Ada call:**

```ada
function Hazen_Williams_Resistance (Length, Diameter, C : Real) return Scalar_Result;
```

**Units and limits:** `Length` and `Diameter` in m, `C` without unit. All three must be finite and greater than 0.

**Result:** `Scalar_Result`: the resistance in s^n/m^(3n-1), with n = 1/0.54.

**Errors:** `Invalid_Input` for length, diameter, C in this order. `No_Value` if the result is not finite.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Loss.Hazen_Williams_Resistance (100.0, 0.2, 130.0);
```

### Manning_Loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

**Package:** `Ricemath_Fluid_Network.Manning`

**Ada call:**

```ada
function Manning_Loss (Q, Length, Diameter, N : Real) return Pair_Result;
```

**Units and limits:** `Q` in m^3/s, `Length` and `Diameter` in m, `N` in s/m^(1/3). `Q` must be finite. The others must be finite and greater than 0.

**Result:** `Pair_Result`: head loss in m and its slope in m per (m^3/s).

**Errors:** `Invalid_Input` for q, length, diameter, n in this order. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Rough.Manning_Loss (0.05, 100.0, 0.2, 0.013);
```

### Minor_Loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

**Package:** `Ricemath_Fluid_Network.Minor`

**Ada call:**

```ada
function Minor_Loss (Q, Diameter, K : Real) return Pair_Result;
```

**Units and limits:** `Q` in m^3/s, `Diameter` in m, `K` is the loss coefficient (no unit). `Q` must be finite. Diameter must be greater than 0. `K` must be 0 or more.

**Result:** `Pair_Result`: head loss in m and its slope in m per (m^3/s).

**Errors:** `Invalid_Input` for the first input that breaks its limit. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Fit.Minor_Loss (0.05, 0.2, 1.5);
```

### Pump_Curve_One_Point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

**Package:** `Ricemath_Fluid_Network.Pump`

**Ada call:**

```ada
function Pump_Curve_One_Point (Flow, Head : Real) return Triple_Result;
```

**Units and limits:** `Flow` in m^3/s and `Head` in m. Both must be finite and greater than 0.

**Result:** `Triple_Result`: the curve `[h0, r, c]`. The head is `h0 - r q^c`, with `q` in m^3/s.

**Errors:** `Invalid_Input` for flow, then head. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Triple_Result := Pumps.Pump_Curve_One_Point (0.02, 30.0);
```

### Pump_Curve_Three_Points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

**Package:** `Ricemath_Fluid_Network.Pump`

**Ada call:**

```ada
function Pump_Curve_Three_Points (Item : Points) return Triple_Result;
```

**Units and limits:** `Points` holds three (flow, head) pairs in m^3/s and m. The first flow is 0. The flows rise and the heads fall.

**Result:** `Triple_Result`: the curve `[h0, r, c]`.

**Errors:** `Invalid_Input` named `points` for a value that is not finite or points in the wrong order. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Triple_Result := Pumps.Pump_Curve_Three_Points ([[0.0, 40.0], [0.02, 30.0], [0.04, 10.0]]);
```

### Pump_Gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

**Package:** `Ricemath_Fluid_Network.Pump`

**Ada call:**

```ada
function Pump_Gain (Curve : Triple; Speed, Q : Real) return Pair_Result;
```

**Units and limits:** `Curve` is `[h0, r, c]`. `Speed` is the relative speed, greater than 0. `Q` is in m^3/s and 0 or more.

**Result:** `Pair_Result`: the head gain in m and its slope in m per (m^3/s).

**Errors:** `Invalid_Input` for curve, speed, q in this order. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Pumps.Pump_Gain ([40.0, 25000.0, 2.0], 1.0, 0.02);
```

### Pump_Flow_At_Head

**In plain words:** Tells you the flow of a pump at a given head gain and speed. Use it when you know the head and want the flow.

**Package:** `Ricemath_Fluid_Network.Pump`

**Ada call:**

```ada
function Pump_Flow_At_Head (Curve : Triple; Speed, Head : Real) return Pair_Result;
```

**Units and limits:** `Curve` is `[h0, r, c]`. `Speed` is greater than 0. `Head` is in m and 0 or more.

**Result:** `Pair_Result`: the flow in m^3/s and `dq/dh`.

**Errors:** `Invalid_Input` for curve, speed, head in this order. `No_Value` if the head is at or above the shutoff head or a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Pumps.Pump_Flow_At_Head ([40.0, 25000.0, 2.0], 1.0, 20.0);
```

### Emitter_Flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

**Package:** `Ricemath_Fluid_Network.Demand`

**Ada call:**

```ada
function Emitter_Flow (Coefficient, Exponent, Pressure : Real) return Pair_Result;
```

**Units and limits:** `Coefficient` in m^3/s at 1 m of pressure, 0 or more. `Exponent` is greater than 0. `Pressure` in m, finite. At or below 0 m the flow is 0.

**Result:** `Pair_Result`: the flow in m^3/s and its slope with the pressure.

**Errors:** `Invalid_Input` for coefficient, exponent, pressure in this order. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Emit.Emitter_Flow (0.001, 0.5, 20.0);
```

### Pressure_Demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

**Package:** `Ricemath_Fluid_Network.Demand`

**Ada call:**

```ada
function Pressure_Demand (Required, P_Min, P_Required, Pressure, Exponent : Real) return Pair_Result;
```

**Units and limits:** `Required` in m^3/s, 0 or more. `P_Min`, `P_Required` and `Pressure` in m. `P_Required` is greater than `P_Min`. `Exponent` is greater than 0.

**Result:** `Pair_Result`: the flow in m^3/s and its slope. The flow is 0 at or below `P_Min` and `Required` at or above `P_Required`.

**Errors:** `Invalid_Input` for required, p_min, p_required, pressure, exponent. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Emit.Pressure_Demand (0.01, 0.0, 20.0, 10.0, 0.5);
```

### Tank_Area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Tank_Area (Item : Tank) return Scalar_Result;
```

**Units and limits:** The tank has elevation, levels and diameter in m. The levels satisfy 0 <= min <= init <= max. The diameter is greater than 0.

**Result:** `Scalar_Result`: the area in m^2.

**Errors:** `Invalid_Input` named elevation, min_level, init_level, max_level or diameter. `No_Value` if the area is not finite.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Tank_Area (T);
```

### Tank_Volume

**In plain words:** Tells you how much water a round tank holds at a given level.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Tank_Volume (Item : Tank; Level : Real) return Scalar_Result;
```

**Units and limits:** `Level` in m, from `Min_Level` to `Max_Level`.

**Result:** `Scalar_Result`: the volume in m^3.

**Errors:** The tank errors of `Tank_Area`, then `Invalid_Input` for level. `No_Value` if the volume is not finite.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Tank_Volume (T, 3.0);
```

### Tank_Step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Tank_Step (Item : Tank; Level, Inflow, Dt : Real) return Scalar_Result;
```

**Units and limits:** `Level` in m, `Inflow` in m^3/s (negative for outflow), `Dt` in s and greater than 0.

**Result:** `Scalar_Result`: the new level in m, held between `Min_Level` and `Max_Level`.

**Errors:** The tank errors of `Tank_Area`, then `Invalid_Input` for level, inflow, dt in this order.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Tank_Step (T, 3.0, 0.01, 600.0);
```

### Pattern_Factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Pattern_Factor (Factors : Real_Array; Step, Time : Real) return Scalar_Result;
```

**Units and limits:** `Factors` has no unit, each 0 or more, and at least one value. `Step` and `Time` in s. `Step` is greater than 0 and `Time` is 0 or more.

**Result:** `Scalar_Result`: the fa
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 12255 bytes)
