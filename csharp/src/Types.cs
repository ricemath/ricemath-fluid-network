using System.Runtime.InteropServices;

namespace RiceMath.FluidNetwork;

/// <summary>A result of two values (the first is the value, the second the derivative or a flag; see the page of each function).</summary>
public readonly record struct Pair(double First, double Second);

/// <summary>Pair result of the f32 form.</summary>
public readonly record struct PairF32(float First, float Second);

/// <summary>A result of three values, such as a pump curve h0, r, c.</summary>
public readonly record struct Triple(double First, double Second, double Third);

/// <summary>Triple result of the f32 form.</summary>
public readonly record struct TripleF32(float First, float Second, float Third);

/// <summary>A tank with a constant diameter, in m.</summary>
public readonly record struct Tank(double Elevation, double InitLevel, double MinLevel, double MaxLevel, double Diameter);

/// <summary>Tank of the f32 form.</summary>
public readonly record struct TankF32(float Elevation, float InitLevel, float MinLevel, float MaxLevel, float Diameter);

/// <summary>A pipe between two nodes.</summary>
public readonly record struct Pipe(nuint Start, nuint End, double Length, double Diameter, double Roughness, double MinorLoss, int Open);

/// <summary>Pipe of the f32 form.</summary>
public readonly record struct PipeF32(nuint Start, nuint End, float Length, float Diameter, float Roughness, float MinorLoss, int Open);

/// <summary>Head loss law: kind 0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning.</summary>
public readonly record struct Law(int Kind, double Viscosity);

/// <summary>Law of the f32 form.</summary>
public readonly record struct LawF32(int Kind, float Viscosity);

/// <summary>Number of items in each section of an input file.</summary>
public readonly record struct InpCounts(nuint Junctions, nuint Reservoirs, nuint Tanks, nuint Pipes);

/// <summary>Times of an input file, in s.</summary>
public readonly record struct InpTimes(double Duration, double HydraulicStep, double PatternStep);

/// <summary>Times of the f32 form.</summary>
public readonly record struct InpTimesF32(float Duration, float HydraulicStep, float PatternStep);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct RawSliceU8
{
    public byte* Data;
    public nuint Len;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
