# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## [0.1.1]

- First Go release.
- Friction factors and head loss: `Reynolds`, `DarcyFrictionFactor`, `DarcyWeisbachLoss`, `ColebrookFrictionFactor`, `ChurchillFrictionFactor`, `HaalandFrictionFactor`, `HazenWilliamsLoss`, `HazenWilliamsResistance`, `ManningLoss`, `MinorLoss`, `PipeLoss`.
- Demand, pump and tank functions: `EmitterFlow`, `PressureDemand`, `PumpCurveOnePoint`, `PumpCurveThreePoints`, `PumpGain`, `PumpFlowAtHead`, `TankArea`, `TankVolume`, `TankStep`, `PatternFactor`, `CurveTankVolume`, `CurveTankLevel`, `TankFillTime`, `CurveTankFillTime`, `CurveTankStep`.
- Solvers: `LdltSolve`, `GgaSolve`, `EpsRun`, `WorkLen`, `CheckSlices`.
- Input file reader: `InpRead`, `InpCounts`, `FlowUnitFactor`.
- Five error types with sentinels for `errors.Is`.
