**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

# ricemath_fluid_network for Ada

## In plain words

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library gives you the head loss of a pipe, the head of a pump, the flow of an emitter and the level of a tank. It also runs a network through time. This page is for the Ada user. The code is native Ada 2022. It has no other library to install.

## Install

The crate `ricemath_fluid_network` is not in the Alire index today. Use a copy of this repository. Then add the crate to your project with the path of the copy:

```text
git clone https://github.com/ricemath/ricemath-fluid-network
alr with ricemath_fluid_network --use=<path of the copy>/ada
```

Or build with the project file `ada/ricemath_fluid_network.gpr` and `gprbuild`:

```text
gprbuild -P <path of the copy>/ada/ricemath_fluid_network.gpr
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

Head and head loss are in m. Flow is in m^3/s. Length and diameter are in m. Time is in s. A function that can fail returns a result record. Its `Kind` is `Success` or an error kind. Read `Value` on success and `Error` otherwise. `Fluid.Text (Error)` gives the text of the error. The result types are `Scalar_Result` (one value), `Pair_Result` (a value and its slope) and `Triple_Result` (three values).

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

**Result:** `Scalar_Result`: the factor at `floor (Time / Step)`, repeated around the pattern.

**Errors:** `Invalid_Input` for factors, step, time in this order. `No_Value` if the index is not finite.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Pattern_Factor ([0.8, 1.2, 1.0], 3600.0, 7200.0);
```

### Curve_Tank_Volume

**In plain words:** Tells you how much water a tank holds at a level, when the tank has a measured curve and not a round shape.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Curve_Tank_Volume (Item : Curve; Level : Real) return Scalar_Result;
```

**Units and limits:** `Item` holds (level, volume) pairs, in m and m^3. Both rise strictly, with at least two pairs.

**Result:** `Scalar_Result`: the volume in m^3, by straight lines between the pairs.

**Errors:** `Invalid_Input` for a bad curve or a level that is not finite or is outside the curve.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Curve_Tank_Volume (C, 2.0);
```

### Curve_Tank_Level

**In plain words:** Tells you the water level of a tank for a given volume, when the tank has a measured curve.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Curve_Tank_Level (Item : Curve; Volume : Real) return Scalar_Result;
```

**Units and limits:** As `Curve_Tank_Volume`, with `Volume` in m^3.

**Result:** `Scalar_Result`: the level in m.

**Errors:** `Invalid_Input` for a bad curve or a volume outside the curve.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Curve_Tank_Level (C, 50.0);
```

### Tank_Fill_Time

**In plain words:** Tells you how long a round tank takes to fill or to empty to its limit.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Tank_Fill_Time (Item : Tank; Level, Inflow : Real) return Scalar_Result;
```

**Units and limits:** `Level` in m, `Inflow` in m^3/s.

**Result:** `Scalar_Result`: the time in s to reach `Max_Level` (inflow above 0) or `Min_Level`.

**Errors:** The tank errors of `Tank_Area`, then `Invalid_Input` for level and inflow.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Tank_Fill_Time (T, 3.0, 0.01);
```

### Curve_Tank_Fill_Time

**In plain words:** Tells you how long a tank with a measured curve takes to fill or to empty to its limit.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Curve_Tank_Fill_Time (Item : Curve; Level, Inflow : Real) return Scalar_Result;
```

**Units and limits:** As `Tank_Fill_Time`, for a tank that has a volume curve.

**Result:** `Scalar_Result`: the time in s.

**Errors:** `Invalid_Input` for a bad curve, level or inflow.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Curve_Tank_Fill_Time (C, 2.0, 0.01);
```

### Curve_Tank_Step

**In plain words:** Tells you the new water level of a tank with a measured curve after some time at a given inflow.

**Package:** `Ricemath_Fluid_Network.Tank_Ops`

**Ada call:**

```ada
function Curve_Tank_Step (Item : Curve; Level, Inflow, Dt : Real) return Scalar_Result;
```

**Units and limits:** As `Tank_Step`, for a tank that has a volume curve. `Dt` in s, greater than 0.

**Result:** `Scalar_Result`: the new level in m, held in the curve.

**Errors:** `Invalid_Input` for a bad curve, level, inflow or dt.

**Example:**

```ada
R : constant Fluid.Scalar_Result := Tanks.Curve_Tank_Step (C, 2.0, 0.01, 600.0);
```

### Inp_Counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

**Package:** `Ricemath_Fluid_Network.Inp`

**Ada call:**

```ada
function Counts (Text : String) return Count_Result;
```

**Units and limits:** `Text` is the text of a network file. The counts have no unit.

**Result:** `Count_Result`: the number of junctions, reservoirs, tanks and pipes.

**Errors:** `Parse` for a bad section header or data before a section. The numbers in the lines are not checked.

**Example:**

```ada
R : constant Files.Count_Result := Files.Counts (Text);
```

### Flow_Unit_Factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

**Package:** `Ricemath_Fluid_Network.Inp`

**Ada call:**

```ada
function Flow_Unit_Factor (Units : Flow_Units) return Real;
```

**Units and limits:** `Units` is one of `CFS, GPM, MGD, IMGD, AFD, LPS, LPM, MLD, CMH, CMD`.

**Result:** `Real`: m^3/s for one file unit.

**Errors:** None.

**Example:**

```ada
F : constant Fluid.Real := Files.Flow_Unit_Factor (Fluid.GPM);
```

### Ldlt_Solve

**In plain words:** Solves a set of linear equations with a symmetric matrix. The network solve uses it at each step.

**Package:** `Ricemath_Fluid_Network.Linalg`

**Ada call:**

```ada
procedure Ldlt_Solve (A, B : in out Real_Array; Status : out Errors.Error_Status);
```

**Units and limits:** `A` holds n * n values by rows (n is `B'Length`). Only the lower triangle is read. `A` must be symmetric and positive definite. No unit.

**Result:** `B` holds the answer `x` of `A x = b`. `A` holds the factors.

**Errors:** `Invalid_Input` named `a` if `A` is too short. `Singular` with the failed row if a pivot is too small.

**Example:**

```ada
Algebra.Ldlt_Solve (A, B, Status);
```

### Work_Len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

**Package:** `Ricemath_Fluid_Network.Model`

**Ada call:**

```ada
function Work_Len (Junctions, Pipes : Natural) return Natural;
```

**Units and limits:** Both inputs are counts. The result must fit `Natural`.

**Result:** `Natural`: junctions * (junctions + 1) + 2 * pipes.

**Errors:** None.

**Example:**

```ada
N : constant Natural := Nets.Work_Len (3, 4);
```

### Check_Slices

**In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

**Package:** `Ricemath_Fluid_Network.Model`

**Ada call:**

```ada
function Check_Slices (Net : Network; Work, Heads, Flows : Real_Array) return Error_Status;
```

**Units and limits:** `Work`, `Heads` in m and `Flows` in m^3/s are your arrays. Their values are not checked.

**Result:** `Error_Status`: `Success` when the sizes are right.

**Errors:** `Invalid_Input` for `work`, `heads` or `flows` with the wrong length, in this order.

**Example:**

```ada
E : constant Fluid.Error_Status := Nets.Check_Slices (Net, Work, Heads, Flows);
```

### Eps_Run

**In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

**Package:** `Ricemath_Fluid_Network.Eps`

**Ada call:**

```ada
function Run (Model : Eps_Model; Opts : Options; Buffers : Eps_Buffers; Results : Eps_Results) return Error_Status;
```

**Units and limits:** Heads and levels in m, flows in m^3/s, steps in s. `Heads` holds steps * junctions values, `Flows` steps * pipes, `Levels` (steps + 1) * tanks. The package takes a `Solve` function as a generic parameter: the steady solver of the network.

**Result:** `Error_Status`: `Success`, or an error. The results are in the arrays of `Results`. After an error they hold partial values.

**Errors:** `Invalid_Input` for a bad tank, network, pattern, step, step count, options or array length. `No_Value` for a value that is not finite. Errors of `Solve` come back unchanged.

**Example:**

```ada
E : constant Fluid.Error_Status := Run (Model, Nets.Standard, Buffers, Results);
```

### Eps_Run_Curve_Euler

**In plain words:** Runs a network through time when the tanks do not have a constant area. Each tank has a table of level and volume. The run uses the explicit Euler level step.

**Package:** `Ricemath_Fluid_Network.Eps`

**Ada call:**

```ada
function Run_Curve_Euler (Model : Eps_Model; Points : Curve_Points; Counts : Count_Array; Opts : Options; Buffers : Eps_Buffers; Results : Eps_Results) return Error_Status;
```

**Units and limits:** As `Run`. `Counts` has one entry for each tank: the number of points of its curve, or 0 for a cylinder tank. `Points` holds all pairs of level (m) and volume (m^3), curve after curve. A curve has at least 2 points, finite, not negative, strictly increasing, and covers the level limits of its tank.

**Result:** `Error_Status`: `Success`, or an error. The results are in the arrays of `Results`. After an error they hold partial values.

**Errors:** `Invalid_Input` with the name `curves` for a wrong count or a curve that is not valid, checked first. After that the errors of `Run`.

**Example:**

```ada
E : constant Fluid.Error_Status := Run_Curve_Euler (Model, Points, Counts, Nets.Standard, Buffers, Results);
```

### Eps_Run_Curve_Trap

**In plain words:** Runs a network through time when the tanks do not have a constant area. Each tank has a table of level and volume. The run uses the trapezoidal level step. It solves the network twice in each step. The results hold the heads and flows of the first solve.

**Package:** `Ricemath_Fluid_Network.Eps`

**Ada call:**

```ada
function Run_Curve_Trap (Model : Eps_Model; Points : Curve_Points; Counts : Count_Array; Opts : Options; Buffers : Eps_Buffers; Results : Eps_Results) return Error_Status;
```

**Units and limits:** As `Run`. `Counts` has one entry for each tank: the number of points of its curve, or 0 for a cylinder tank. `Points` holds all pairs of level (m) and volume (m^3), curve after curve. A curve has at least 2 points, finite, not negative, strictly increasing, and covers the level limits of its tank. `Work` needs `nj (nj + 1) + 2 np + nj + np` values.

**Result:** `Error_Status`: `Success`, or an error. The results are in the arrays of `Results`. After an error they hold partial values.

**Errors:** `Invalid_Input` with the name `curves` for a wrong count or a curve that is not valid, checked first. After that the errors of `Run`.

**Example:**

```ada
E : constant Fluid.Error_Status := Run_Curve_Trap (Model, Points, Counts, Nets.Standard, Buffers, Results);
```

Not in this language: gga_solve, batch_kernel, minor_loss_batch, reynolds_batch, force_scalar_kernel

The functions in the line above are in the other languages. They are not in the Ada package yet.

### Inp_Read

**In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

**Package:** `Ricemath_Fluid_Network.Inp`

**Ada call:**

```ada
function Read (Text : String; Tables : in out Inp_Tables) return Option_Result;
```

**Units and limits:** Call `Counts` first and give tables of exactly those lengths. The values keep the units of the file. Use `Flow_Unit_Factor` on flows. The ids are ranges of `Text`. A pipe can name a node of a later section. The options are GPM and H-W when the file has none.

**Result:** `Option_Result`: the flow units and the head loss formula of the file.

**Errors:** `Invalid_Input` with the name `tables` when a table has the wrong length. `Parse` with the line number for too few fields, a bad number, a bad status, an unknown option value or an unknown node. After an error the tables can be partly written.

**Example:**

```ada
Options : constant Inp.Option_Result := Inp.Read (Text, Tables);
```

### Pump_Read

**In plain words:** Reads one pump from the `[PUMPS]` section of a network file. Use it to get the two nodes of the pump, the name of its head curve, its power and its speed.

**Package:** `Ricemath_Fluid_Network.Inp`

**Ada call:**

```ada
function Pump_Read (Text : String; Index : Natural) return Pump_Result;
```

**Units and limits:** `Index` counts from 0. `Found` is `False` when the file has fewer pumps. `Speed` is 1 when the row has no `SPEED`. The words `HEAD`, `POWER` and `SPEED` can be in any case.

**Result:** `Pump_Result`: ranges of `Text` for the id, the two nodes and the curve (an empty range when there is no curve), the power and the speed.

**Errors:** `Parse` with the line number for too few fields, a keyword without a value, an unknown keyword or a bad number.

**Example:**

```ada
R : constant Inp.Pump_Result := Inp.Pump_Read (Text, 0);
```

### Valve_Read

**In plain words:** Reads one valve from the `[VALVES]` section of a network file. Use it to get the nodes, the type, the size and the setting of the valve.

**Package:** `Ricemath_Fluid_Network.Inp`

**Ada call:**

```ada
function Valve_Read (Text : String; Index : Natural) return Valve_Result;
```

**Units and limits:** `Index` counts from 0. The type is PRV, PSV, PBV, FCV, TCV or GPV, in any case. `Minor_Loss` is 0 when the row has no value. The diameter and the setting keep the unit of the file.

**Result:** `Valve_Result`: ranges of `Text` for the id and the two nodes, the diameter, the type, the setting and the minor loss.

**Errors:** `Parse` with the line number for too few fields, a bad number or an unknown type.

**Example:**

```ada
R : constant Inp.Valve_Result := Inp.Valve_Read (Text, 0);
```

### Convert_Si

**In plain words:** Changes the numbers of a network that you read from a file to SI units (metres and m^3/s). Use it after you read the tables and before you solve the network.

**Package:** `Ricemath_Fluid_Network.Inp`

**Ada call:**

```ada
function Convert_Si
  (Units : Flow_Units; Tables : in out Inp_Tables) return Error_Status;
```

**Units and limits:** Lengths, elevations, heads and tank levels are multiplied by `Length_Factor`. Tank and pipe diameters use `Length_Factor` and `Diameter_Factor` as in the Rust function. Demands use `Flow_Unit_Factor`.

**Result:** `Error_Status`: `Success` when all values are converted.

**Errors:** `No_Value` when a result is not finite. The tables are then partly converted.

**Example:**

```ada
E : constant Fluid.Error_Status := Inp.Convert_Si (Fluid.GPM, Tables);
```

### Write

**In plain words:** Writes a network as the text of a network file. Use it to save a network that you made or changed.

**Package:** `Ricemath_Fluid_Network.Inp`

**Ada call:**

```ada
function Write
  (Options : Inp_Options; Tables : Inp_Tables;
   Text : String; Item : in out String) return Natural_Result;
```

**Units and limits:** The ids are ranges of `Text`. Values are written in the units they have. Each number is the shortest decimal that reads back to the same value. The sections are JUNCTIONS, RESERVOIRS, TANKS, PIPES and OPTIONS, then END. An id must not hold a space, a tab, `;` or `[`.

**Result:** `Natural_Result`: the number of characters written at the start of `Item`.

**Errors:** `Invalid_Input` named `tables` for id lists that do not match the value lists, a pipe node out of range or an id that cannot be read back. `Invalid_Input` named `out` when `Item` is too short.

**Example:**

```ada
R : constant Fluid.Natural_Result := Inp.Write (Options, Tables, Text, Buffer);
```

### Reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

**Package:** `Ricemath_Fluid_Network.Darcy`

**Ada call:**

```ada
function Reynolds (Q, Diameter, Viscosity : Real) return Scalar_Result;
```

**Units and limits:** `Q` in m^3/s, `Diameter` in m, `Viscosity` in m^2/s. `Q` must be finite. The others must be finite and greater than 0.

**Result:** `Scalar_Result`: the Reynolds number, no unit.

**Errors:** `Invalid_Input` for q, diameter, viscosity in this order. `No_Value` if the result is not finite.

**Example:**

```ada
Re : constant Fluid.Scalar_Result := Fric.Reynolds (0.05, 0.2, 1.0E-6);
```

### Darcy_Friction_Factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

**Package:** `Ricemath_Fluid_Network.Darcy`

**Ada call:**

```ada
function Darcy_Friction_Factor (Re, Rel_Roughness : Real) return Scalar_Result;
```

**Units and limits:** `Re` has no unit and must be finite and greater than 0. `Rel_Roughness` is roughness divided by diameter and must be finite and not less than 0. The factor is 64 / Re up to Re 2000, Swamee-Jain from Re 4000, and a smooth blend between.

**Result:** `Scalar_Result`: the Darcy friction factor.

**Errors:** `Invalid_Input` for re, then rel_roughness. `No_Value` if the result is not finite.

**Example:**

```ada
F : constant Fluid.Scalar_Result := Fric.Darcy_Friction_Factor (1.0E5, 1.0E-4);
```

### Darcy_Weisbach_Loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

**Package:** `Ricemath_Fluid_Network.Darcy`

**Ada call:**

```ada
function Darcy_Weisbach_Loss
  (Q, Length, Diameter, Roughness, Viscosity : Real) return Pair_Result;
```

**Units and limits:** `Q` in m^3/s, `Length`, `Diameter` and `Roughness` in m, `Viscosity` in m^2/s. `Q` must be finite. `Length`, `Diameter` and `Viscosity` must be finite and greater than 0. `Roughness` must be finite and not less than 0.

**Result:** `Pair_Result`: head loss in m and its slope in m per (m^3/s).

**Errors:** `Invalid_Input` for q, length, diameter, roughness, viscosity in this order. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Fric.Darcy_Weisbach_Loss (0.05, 100.0, 0.2, 1.0E-4, 1.0E-6);
```

### Darcy_Weisbach_Loss_Cw

**In plain words:** Tells you how much head the water loses in a pipe, with the exact Colebrook-White friction factor.

**Package:** `Ricemath_Fluid_Network.Law_Variants`

**Ada call:**

```ada
function Darcy_Weisbach_Loss_Cw
  (Q, Length, Diameter, Roughness, Viscosity : Real) return Pair_Result;
```

**Units and limits:** Same units and limits as `Darcy_Weisbach_Loss`. The friction factor is Colebrook-White from Re 4000, a straight line between Re 2000 and 4000, and 64 / Re below.

**Result:** `Pair_Result`: head loss in m and its slope in m per (m^3/s).

**Errors:** `Invalid_Input` for q, length, diameter, roughness, viscosity in this order. `No_Convergence` if the Colebrook steps do not finish. `No_Value` if a result is not finite.

**Example:**

```ada
R : constant Fluid.Pair_Result := Var.Darcy_Weisbach_Loss_Cw (0.1, 500.0, 0.3, 1.0E-4, 1.0E-6);
```

### Colebrook_Friction_Factor

**In plain words:** Gives the friction factor for turbulent flow by the Colebrook-White equation, and its slope.

**Package:** `Ricemath_Fluid_Network.Darcy`

**Ada call:**

```ada
function Colebrook_Friction_Factor (Re, Rel_Roughness : Real) return Pair_Result;
```

**Units and limits:** `Re` must be finite and at least 4000. `Rel_Roughness` must be finite and in [0, 1].

**Result:** `Pair_Result`: the factor and its slope with respect to Re.

**Errors:** `Invalid_Input` for re, then rel_roughness. `No_Convergence` after 30 steps. `No_Value` if a result is not finite.

**Example:**

```ada
F : constant Fluid.Pair_Result := Fric.Colebrook_Friction_Factor (1.0E5, 0.0);
```

### Churchill_Friction_Factor

**In plain words:** Gives the friction factor for any flow by the Churchill formula.

**Package:** `Ricemath_Fluid_Network.Darcy`

**Ada call:**

```ada
function Churchill_Friction_Factor (Re, Rel_Roughness : Real) return Scalar_Result;
```

**Units and limits:** `Re` must be finite and greater than 0. `Rel_Roughness` must be finite and in [0, 1].

**Result:** `Scalar_Result`: the Darcy friction factor.

**Errors:** `Invalid_Input` for re, then rel_roughness. `No_Value` if the result is not finite.

**Example:**

```ada
F : constant Fluid.Scalar_Result := Fric.Churchill_Friction_Factor (1.0E5, 1.0E-4);
```

### Haaland_Friction_Factor

**In plain words:** Gives the friction factor for turbulent flow by the Haaland formula.

**Package:** `Ricemath_Fluid_Network.Darcy`

**Ada call:**

```ada
function Haaland_Friction_Factor (Re, Rel_Roughness : Real) return Scalar_Result;
```

**Units and limits:** `Re` must be finite and greater than 0. `Rel_Roughness` must be finite and in [0, 1].

**Result:** `Scalar_Result`: the Darcy friction factor.

**Errors:** `Invalid_Input` for re, then rel_roughness. `No_Value` if the inverse square root is not positive or the result is not finite.

**Example:**

```ada
F : constant Fluid.Scalar_Result := Fric.Haaland_Friction_Factor (1.0E5, 1.0E-4);
```

### Pipe_Loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

`Ricemath_Fluid_Network.Loss.Pipe_Loss` combines the selected major head loss
with the pipe's minor loss. Instantiate `Fluid.Loss` after the root generic package.

```ada
function Pipe_Loss
  (Loss_Law : Law; Item : Pipe; Q : Real) return Pair_Result;
```

`Q` is in m^3/s; pipe lengths and head loss are in m. The result is
`[h, dh/dq]`. Roughness means C, absolute roughness or Manning n according
to `Loss_Law`. Length, diameter and roughness must be finite and positive;
minor loss must be finite and nonnegative. Darcy viscosity must be finite
and positive. Validation checks law, pipe, then flow. Invalid inputs return
`Invalid_Input`; a nonfinite component or sum returns `No_Value`. Endpoints
and open status do not affect the loss. Both `Float` and `Long_Float` are supported.

## Uncertain forms

The generic package `Ricemath_Fluid_Network.Uncertain` has a same-name overload with a `Measured` (value and standard deviation) for each input, and an optional correlation matrix, for these functions: minor_loss, emitter_flow, pressure_demand, hazen_williams_resistance, hazen_williams_loss, hazen_williams_loss_rhw, manning_loss, bulk_decay, wall_rate_first_order, pipe_travel_time, pipe_step_outlet_lag, pump_curve_one_point, pump_gain, pump_flow_at_head, tank_cmix_step.

These C functions with a `_u` or `_propagate` form have no Ada overload: reynolds, darcy_friction_factor, churchill_friction_factor, colebrook_friction_factor, haaland_friction_factor, darcy_weisbach_loss, darcy_weisbach_loss_cw. Reason: the plain functions are now in the Ada packages `Darcy` and `Law_Variants`. The uncertain overloads are a separate task row, because the value of an uncertain result must have the bits of the plain result.

Plain call and uncertain call of `Minor_Loss`. The plain call is unchanged. The uncertain call takes a `Measured` (value, standard deviation) for each input, and the value of its first output has the bits of the plain result. The other functions of the list follow the same pattern.

```ada
package Unc is new Fluid.Uncertain;
--  plain call
R : constant Fluid.Pair_Result := Fit.Minor_Loss (0.05, 0.2, 1.5);
--  uncertain call: Q = 0.05 +/- 0.001 m^3/s, other inputs exact
U : constant Unc.Output_Result :=
  Unc.Minor_Loss ((0.05, 0.001), Unc.Exact (0.2), Unc.Exact (1.5));
```

## Example

The program `ada/examples/example.adb` uses the code of `ada/examples/docs_example.adb`. The first part gives the head loss of a pipe. The second part shows an error.

<!-- code of ada/examples/docs_example.adb -->

```ada
with Ada.Text_IO;
with Ricemath_Fluid_Network;
with Ricemath_Fluid_Network.Demand;
with Ricemath_Fluid_Network.Headloss;

package body Docs_Example with SPARK_Mode => Off is
   package Fluid is new Ricemath_Fluid_Network (Long_Float);
   package Loss is new Fluid.Headloss;
   package Emit is new Fluid.Demand;
   package Long_IO is new Ada.Text_IO.Float_IO (Long_Float);
   LF : constant Character := Character'Val (10);

   function Image (Value : Long_Float) return String;
   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Long_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for First in Buffer'Range loop
         if Buffer (First) /= ' ' then
            return Buffer (First .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   function Output return String is
      Pipe_Loss : constant Fluid.Pair_Result :=
        Loss.Hazen_Williams_Loss (0.05, 100.0, 0.2, 130.0);
      Bad       : constant Fluid.Pair_Result :=
        Emit.Emitter_Flow (-1.0, 0.5, 10.0);
      use type Fluid.Status_Kind;
   begin
      if Pipe_Loss.Kind /= Fluid.Errors.Success
        or else Bad.Kind /= Fluid.Errors.Invalid_Input
      then
         return "unexpected status";
      end if;
      return
        "h=" & Image (Pipe_Loss.Value (0))
        & " dh/dq=" & Image (Pipe_Loss.Value (1)) & LF
        & Fluid.Text (Bad.Error);
   end Output;
end Docs_Example;
```

<!-- expected output of ada/examples/docs_example.adb -->

```text
h=1.283961 dh/dq=47.554110
invalid input coefficient: must be finite and not less than 0
```

## Release notes

- 0.1.2: the Ada package has the functions of this page; `Version` is 0.1.2, as in `Cargo.toml`.
- 0.1.1: the Ada package has the functions of this page.

## Technical notes

An AUnit test keeps the code and the output in this page equal to the files.

The tests are in `ada/tests`. They replay the fixture files of the repository for `Float` and `Long_Float`, and check this page. `tools/gate.sh` builds the library, runs the checks and runs the tests. The gate does not skip the tests: when `gprbuild` or the AUnit project `aunit.gpr` is missing, the test step fails and names the tool. The output has the count of the tests that ran.

The coverage test `tests/ada_uncertain_coverage.rs` (run by `tools/gate.sh`) reads the C header and `ada/src`. It fails when a function with a `_u` or `_propagate` form has no same-name overload and no reason in its list.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
