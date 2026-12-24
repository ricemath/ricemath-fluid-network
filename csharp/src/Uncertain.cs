using System.Globalization;
using System.Text;

namespace RiceMath.FluidNetwork;

/// <summary>A measured number: a value and its standard deviation (same unit as the value).</summary>
public readonly record struct Measured
{
    /// <summary>Makes a measured number.</summary>
    /// <exception cref="FluidNetworkException">Kind InvalidStdDev when stdDev is negative, infinite or NaN.</exception>
    public Measured(double value, double stdDev)
    {
        if (!double.IsFinite(stdDev) || stdDev < 0.0)
        {
            throw FluidNetworkException.InvalidStdDev("value", stdDev);
        }

        Value = value;
        StdDev = stdDev;
    }

    /// <summary>The nominal value.</summary>
    public double Value { get; init; }

    /// <summary>The standard deviation.</summary>
    public double StdDev { get; init; }

    /// <summary>A number with no uncertainty.</summary>
    public static Measured Exact(double x) => new(x, 0.0);
}

/// <summary>A warning about an input of a call. Kind is <c>near_limit</c>.</summary>
public readonly record struct Warning(string Kind, string Input)
{
    /// <inheritdoc />
    public override string ToString() => Input.Length > 0 ? $"{Kind}: {Input}" : Kind;
}

/// <summary>One output of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed record Uncertain
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    private Uncertain(string name, double value, double stdDev, double[] gradient, IReadOnlyList<Warning> warnings, string? reason)
    {
        Name = name;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>The name of the output.</summary>
    public string Name { get; }

    /// <summary>Warnings of the call; empty when none.</summary>
    public IReadOnlyList<Warning> Warnings { get; }

    /// <summary>The reason an output is unavailable, or null.</summary>
    public string? Reason { get; }

    /// <summary>True when the output has a value and a standard deviation.</summary>
    public bool IsAvailable => Reason is null;

    /// <summary>The value; the same bits as the plain call.</summary>
    /// <exception cref="FluidNetworkException">Kind UnavailableOutput when the output is unavailable.</exception>
    public double Value => Need(value);

    /// <summary>The standard deviation of the output.</summary>
    /// <exception cref="FluidNetworkException">Kind UnavailableOutput when the output is unavailable.</exception>
    public double StdDev => Need(stdDev);

    /// <summary>The partial derivatives of the output for each input, in the order of the plain call.</summary>
    /// <exception cref="FluidNetworkException">Kind UnavailableOutput when the output is unavailable.</exception>
    public IReadOnlyList<double> Gradient => Reason is null ? gradient : throw FluidNetworkException.Unavailable(Name, Reason);

    internal static Uncertain Available(string name, double value, double stdDev, double[] gradient, IReadOnlyList<Warning> warnings) =>
        new(name, value, stdDev, gradient, warnings, null);

    internal static Uncertain Unavailable(string name, string reason) =>
        new(name, double.NaN, double.NaN, Array.Empty<double>(), Array.Empty<Warning>(), reason);

    private double Need(double x) => Reason is null ? x : throw FluidNetworkException.Unavailable(Name, Reason);

    /// <inheritdoc />
    public override string ToString()
    {
        if (Reason is not null)
        {
            return $"{Name}: unavailable ({Reason})";
        }

        StringBuilder b = new();
        b.Append(CultureInfo.InvariantCulture, $"{Name}: {value:R} +/- {stdDev:R}");
        foreach (Warning w in Warnings)
        {
            b.Append(CultureInfo.InvariantCulture, $" [warning {w}]");
        }

        return b.ToString();
    }
}

internal static unsafe class Propagator
{
    private const int NoteNearLimit = 1;
    private const int NoteUnavailable = 2;

    internal delegate int Call(double* v, double* s, double* c, double* ov, double* os, int* on, double* og, ErrorDetail* d);

    internal static Uncertain[] Run(Call call, string[] inputNames, string[] outputNames,
        ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> corr)
    {
        int n = inputNames.Length;
        int m = outputNames.Length;
        if (values.Length != n || stdDevs.Length != n)
        {
            throw new ArgumentException($"{n} values and {n} standard deviations are needed.");
        }

        if (corr.Length != 0 && corr.Length != n * n)
        {
            throw new ArgumentException($"The correlation matrix needs {n * n} items (row by row) or none.");
        }

        for (int i = 0; i < n; i++)
        {
            if (!double.IsFinite(stdDevs[i]) || stdDevs[i] < 0.0)
            {
                throw FluidNetworkException.InvalidStdDev(inputNames[i], stdDevs[i]);
            }
        }

        double[] ov = new double[m];
        double[] os = new double[m];
        int[] on = new int[m];
        double[] og = new double[m * n];
        ErrorDetail d = default;
        int rc;
        fixed (double* pv = values)
        fixed (double* ps = stdDevs)
        fixed (double* pc = corr)
        fixed (double* pov = ov)
        fixed (double* pos = os)
        fixed (int* pon = on)
        fixed (double* pog = og)
        {
            rc = call(pv, ps, corr.Length == 0 ? null : pc, pov, pos, pon, pog, &d);
        }

        if (rc != 0)
        {
            throw FluidNetworkException.Create(rc, in d);
        }

        Uncertain[] result = new Uncertain[m];
        for (int k = 0; k < m; k++)
        {
            int kind = on[k] & 0xFF;
            int position = (on[k] >> 8) - 1;
            string input = position >= 0 && position < n ? inputNames[position] : string.Empty;
            if (kind == NoteUnavailable)
            {
                result[k] = Uncertain.Unavailable(outputNames[k],
                    "no standard deviation is available" + (input.Length > 0 ? $" because of {input}" : string.Empty));
                continue;
            }

            Warning[] warnings = kind == NoteNearLimit ? new[] { new Warning("near_limit", input) } : Array.Empty<Warning>();
            result[k] = Uncertain.Available(outputNames[k], ov[k], os[k], og.AsSpan(k * n, n).ToArray(), warnings);
        }

        return result;
    }
}
