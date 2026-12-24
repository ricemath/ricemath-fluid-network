using System.Globalization;
using System.Reflection;
using RiceMath.FluidNetwork;

internal static partial class Program
{
    // Plain calls with double and float arguments must compile without a cast and keep their result.
    private static void PlainCallsStayUnambiguous()
    {
        double d = FluidNetwork.Reynolds(0.01, 0.1, 1e-6);
        float f = FluidNetwork.Reynolds(0.01f, 0.1f, 1e-6f);
        Pair p = FluidNetwork.EmitterFlow(0.5, 0.5, 10.0);
        PairF32 q = FluidNetwork.EmitterFlow(0.5f, 0.5f, 10.0f);
        Check(d > 0 && f > 0 && p.First > 0 && q.First > 0, "plain results");
        Uncertain u = FluidNetwork.Reynolds(Measured.Exact(0.01), Measured.Exact(0.1), Measured.Exact(1e-6));
        Check(BitConverter.DoubleToInt64Bits(u.Value) == BitConverter.DoubleToInt64Bits(d), "exact input keeps the bits");
        Check(u.StdDev == 0.0, "exact input gives std_dev 0");
    }

    // Every function with a Measured overload keeps the plain bits for exact inputs.
    private static void EveryOverloadKeepsPlainBits()
    {
        double[][] cases =
        [
            [0.01, 0.1, 1e-6], [1e5, 1e-3], [1e5, 1e-3], [0.01, 100, 0.2, 1e-4, 1e-6],
            [0.5, 0.5, 10], [0.01, 0, 20, 10, 0.5], [100, 0.2, 120], [0.01, 100, 0.2, 120],
            [0.01, 100, 0.2, 0.013], [0.01, 0.2, 5], [0.05, 30], [1.0, 1e-5, 100],
            [1e-6, 1e-4, 0.1], [100, 0.2, 0.01], [1, 0.5, 1e-5, 100, 50], [100, 1, 0.5, 0.1, 0.05, 10],
        ];
        string[] names =
        [
            "Reynolds", "DarcyFrictionFactor", "ChurchillFrictionFactor", "DarcyWeisbachLoss",
            "EmitterFlow", "PressureDemand", "HazenWilliamsResistance", "HazenWilliamsLoss",
            "ManningLoss", "MinorLoss", "PumpCurveOnePoint", "BulkDecay",
            "WallRateFirstOrder", "PipeTravelTime", "PipeStepOutletLag", "TankCmixStep",
        ];
        for (int c = 0; c < names.Length; c++)
        {
            double[] x = cases[c];
            MethodInfo plain = typeof(FluidNetwork).GetMethod(names[c], Enumerable.Repeat(typeof(double), x.Length).ToArray())!;
            MethodInfo meas = typeof(FluidNetwork).GetMethod(names[c], Enumerable.Repeat(typeof(Measured), x.Length).ToArray())!;
            object want = plain.Invoke(null, x.Select(v => (object)v).ToArray())!;
            object got = meas.Invoke(null, x.Select(v => (object)Measured.Exact(v)).ToArray())!;
            double[] w = want switch
            {
                double a => [a],
                Pair a => [a.First, a.Second],
                Triple a => [a.First, a.Second, a.Third],
                _ => throw new InvalidOperationException("type"),
            };
            Uncertain[] g = got is Uncertain one ? [one] : (Uncertain[])got;
            Check(g.Length == w.Length, $"{names[c]} output count");
            for (int k = 0; k < w.Length; k++)
            {
                Check(BitConverter.DoubleToInt64Bits(g[k].Value) == BitConverter.DoubleToInt64Bits(w[k]), $"{names[c]} bits {k}");
                Check(g[k].StdDev == 0.0, $"{names[c]} std_dev {k}");
            }
        }
    }

    // Replays the mpmath table: gradients by function and output.
    private static void ReplayReference()
    {
        int rows = 0;
        foreach (string line in File.ReadLines("tests/data/uncertain_reference.tsv"))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            double[] x = Parse(f[2]);
            double[] g = Parse(f[3]);
            MethodInfo m = typeof(FluidNetwork).GetMethod(Pascal(f[0]), Enumerable.Repeat(typeof(Measured), x.Length).ToArray())!;
            object r = m.Invoke(null, x.Select(v => (object)Measured.Exact(v)).ToArray())!;
            Uncertain u = r is Uncertain one ? one : ((Uncertain[])r)[int.Parse(f[1], CultureInfo.InvariantCulture)];
            for (int i = 0; i < g.Length; i++)
            {
                Check(Math.Abs(u.Gradient[i] - g[i]) <= 1e-6 * Math.Abs(g[i]) + 1e-300, $"{f[0]} gradient {i}");
            }

            rows++;
        }

        Check(rows > 0, "reference rows read");
    }

    private static void StdDevAndCorrelation()
    {
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            FluidNetworkException e = Throws(() => new Measured(1.0, bad));
            Check(e.Kind == ErrorKind.InvalidStdDev && e.Field == "std_dev", "std_dev error");
            Check(e.Message.Contains("std_dev", StringComparison.Ordinal), "message names std_dev");
        }

        double[] x = [0.01, 0.1, 1e-6];
        double[] s = [1e-4, 1e-3, 1e-8];
        Uncertain ind = FluidNetwork.ReynoldsPropagate(x, s, default)[0];
        double[] eye = [1, 0, 0, 0, 1, 0, 0, 0, 1];
        Uncertain withEye = FluidNetwork.ReynoldsPropagate(x, s, eye)[0];
        Check(ind.StdDev == withEye.StdDev, "identity matrix equals none");
        double[] full = [1, 0.5, 0, 0.5, 1, 0, 0, 0, 1];
        double[] gr = ind.Gradient.ToArray();
        double v = 0;
        for (int i = 0; i < 3; i++)
        {
            for (int j = 0; j < 3; j++)
            {
                v += gr[i] * gr[j] * s[i] * s[j] * full[(i * 3) + j];
            }
        }

        Uncertain cor = FluidNetwork.ReynoldsPropagate(x, s, full)[0];
        Check(Math.Abs(cor.StdDev - Math.Sqrt(v)) <= 1e-12 * Math.Sqrt(v), "correlated std_dev");
        Check(Throws(() => FluidNetwork.ReynoldsPropagate(x, [-1, 0, 0], default)).Kind == ErrorKind.InvalidStdDev, "negative span std_dev");
    }

    private static FluidNetworkException Throws(Action a)
    {
        try
        {
            a();
        }
        catch (FluidNetworkException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void NearLimitAndReadme()
    {
        Uncertain plain = FluidNetwork.Reynolds(new Measured(0.01, 1e-4), new Measured(0.1, 1e-3), new Measured(1e-6, 1e-8));
        Check(plain.Warnings.Count == 0, "no warning far from the limit");
        Uncertain near = FluidNetwork.Reynolds(new Measured(0.01, 1e-4), new Measured(0.1, 0.06), new Measured(1e-6, 1e-8));
        Check(near.Warnings.Count == 1 && near.Warnings[0].Kind == "near_limit" && near.Warnings[0].Input == "diameter", "near_limit names the input");
        Check(near.ToString().Contains("near_limit: diameter", StringComparison.Ordinal), "ToString shows the warning");
        Check(near.IsAvailable, "near_limit is not a failure");

        string readme = File.ReadAllText("csharp/README.md");
        Uncertain a = FluidNetwork.Reynolds(new Measured(0.01, 1e-4), new Measured(0.1, 1e-3), new Measured(1e-6, 1e-8));
        string[] lines =
        [
            $"plain {FluidNetwork.Reynolds(0.01, 0.1, 1e-6).ToString("F3", CultureInfo.InvariantCulture)}",
            $"uncertain {a.Value.ToString("F3", CultureInfo.InvariantCulture)} +/- {a.StdDev.ToString("F3", CultureInfo.InvariantCulture)}",
            $"near {near.Warnings[0]}",
        ];
        foreach (string l in lines)
        {
            Check(readme.Contains(l, StringComparison.Ordinal), $"README lacks output line: {l}");
        }
    }

    private static void UncertainTests()
    {
        PlainCallsStayUnambiguous();
        EveryOverloadKeepsPlainBits();
        ReplayReference();
        StdDevAndCorrelation();
        NearLimitAndReadme();
    }
}
