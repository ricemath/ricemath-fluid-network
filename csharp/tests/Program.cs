using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.FluidNetwork;

// Console tests: the exit code is not zero when a test fails. Run from the repository root.
internal static partial class Program
{
    private static int failures;

    // Functions of the header that the binding does not wrap yet; the README names each one.
    private static readonly string[] Pending =
    [
        "check_slices", "gga_solve", "inp_read", "eps_run",
        "eps_run_curve_euler", "eps_run_curve_trap",
        "inp_convert_si", "inp_write", "sparse_pcg_solve",
    ];

    // Functions that have no method on purpose; the README gives the reason.
    private static readonly string[] Excluded = ["error_kind", "error_kind_name", "version"];

    private static int Main(string[] args)
    {
        string built = Path.GetFullPath("target/release/libricemath_fluid_network_capi.so");
        if (!args.Contains("package") && !Directory.Exists(Path.Combine(AppContext.BaseDirectory, "runtimes")) && string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_FLUID_NETWORK_LIB")) && File.Exists(built))
        {
            Environment.SetEnvironmentVariable("RICEMATH_FLUID_NETWORK_LIB", built);
        }

        Run("coverage", Coverage);
        Run("replay", Replay);
        Run("errors", Errors);
        Run("threads", Threads);
        Run("slices", Slices);
        Run("uncertain", UncertainTests);
        Run("inp", InpRecords);
        Console.WriteLine(failures == 0 ? "C# TESTS OK" : $"C# TESTS FAILED: {failures}");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine($"ok {name}");
        }
        catch (Exception e)
        {
            failures++;
            Console.WriteLine($"FAIL {name}: {e.Message}");
        }
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string s) =>
        string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p.Substring(1)));

    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_fluidnetwork.h");
        string readme = File.ReadAllText("csharp/README.md");
        var methods = typeof(FluidNetwork).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        var names = Regex.Matches(header, @"rm_fluidnetwork_(\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
        Check(names.Count > 100, "header functions not found");
        foreach (string n in names)
        {
            bool f32 = n.EndsWith("_f32", StringComparison.Ordinal);
            string b = f32 ? n[..^4] : n;
            if (Pending.Contains(b) || Excluded.Contains(b))
            {
                Check(readme.Contains($"`{b}`", StringComparison.Ordinal), $"README does not name {b}");
                continue;
            }

            string m = Pascal(b);
            Check(methods.Contains(m) || (f32 && methods.Contains(m + "F32")), $"no C# method for {n}");
        }
    }

    private static double[] Parse(string text) =>
        text.Split(',').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();

    private static void Replay()
    {
        var scalar = new Dictionary<string, Func<double[], double>>
        {
            ["reynolds"] = a => FluidNetwork.Reynolds(a[0], a[1], a[2]),
            ["darcy_friction_factor"] = a => FluidNetwork.DarcyFrictionFactor(a[0], a[1]),
            ["churchill_friction_factor"] = a => FluidNetwork.ChurchillFrictionFactor(a[0], a[1]),
            ["haaland_friction_factor"] = a => FluidNetwork.HaalandFrictionFactor(a[0], a[1]),
            ["hazen_williams_resistance"] = a => FluidNetwork.HazenWilliamsResistance(a[0], a[1], a[2]),
        };
        var pair = new Dictionary<string, Func<double[], Pair>>
        {
            ["hazen_williams_loss"] = a => FluidNetwork.HazenWilliamsLoss(a[0], a[1], a[2], a[3]),
            ["darcy_weisbach_loss"] = a => FluidNetwork.DarcyWeisbachLoss(a[0], a[1], a[2], a[3], a[4]),
            ["colebrook_friction_factor"] = a => FluidNetwork.ColebrookFrictionFactor(a[0], a[1]),
            ["manning_loss"] = a => FluidNetwork.ManningLoss(a[0], a[1], a[2], a[3]),
            ["minor_loss"] = a => FluidNetwork.MinorLoss(a[0], a[1], a[2]),
            ["emitter_flow"] = a => FluidNetwork.EmitterFlow(a[0], a[1], a[2]),
            ["pressure_demand"] = a => FluidNetwork.PressureDemand(a[0], a[1], a[2], a[3], a[4]),
        };
        double eps = Math.BitDecrement(1.0) is var d ? 1.0 - d : 0;
        eps = Math.BitIncrement(1.0) - 1.0;
        int count = 0;
        foreach (string line in File.ReadLines("tests/fixtures/values.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            if (f.Length < 6 || f[2] != "-")
            {
                continue;
            }

            double[] input = Parse(f[1]);
            double expected = double.Parse(f[3], CultureInfo.InvariantCulture);
            double scale = double.Parse(f[4], CultureInfo.InvariantCulture);
            double k = double.Parse(f[5], CultureInfo.InvariantCulture);
            double got;
            if (scalar.TryGetValue(f[0], out var sf))
            {
                got = sf(input);
            }
            else if (pair.TryGetValue(f[0], out var pf))
            {
                Pair r = pf(input[1..]);
                got = (int)input[0] == 0 ? r.First : r.Second;
            }
            else
            {
                continue;
            }

            double bound = k * ((eps * scale) + double.Epsilon * Math.Pow(2, 52));
            bound = k * ((eps * scale) + 2.2250738585072014e-308);
            Check(Math.Abs(got - expected) <= bound, $"{f[0]} {f[1]}: got {got}, fixture {expected}");
            count++;
        }

        Check(count >= 100, $"only {count} fixture rows replayed");
        Console.WriteLine($"  replayed {count} rows");
    }

    private static void Errors()
    {
        var e = Assert<FluidNetworkException>(() => FluidNetwork.Reynolds(1.0, 0.0, 1e-6));
        Check(e.Kind == ErrorKind.InvalidInput, $"kind was {e.Kind}");
        Check(e.Argument == 1, $"argument was {e.Argument}");
        Console.WriteLine($"  {e.Message}");
        var s = Assert<ArgumentException>(() => FluidNetwork.NodeMix(new double[2], new double[3]));
        Check(s.ParamName == "concs", "the argument error names the span");
        Assert<FluidNetworkException>(() => FluidNetwork.PumpCurveOnePoint(0.0, 0.0));
    }

    private static T Assert<T>(Action a) where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException($"no {typeof(T).Name} was raised");
    }

    private static void Threads()
    {
        double expected = FluidNetwork.Reynolds(0.01, 0.1, 1e-6);
        var tasks = Enumerable.Range(0, 4).Select(_ => Task.Run(() =>
        {
            for (int i = 0; i < 20000; i++)
            {
                if (FluidNetwork.Reynolds(0.01, 0.1, 1e-6) != expected)
                {
                    throw new InvalidOperationException("thread result differs");
                }

                try
                {
                    FluidNetwork.Reynolds(1.0, 0.0, 1e-6);
                    throw new InvalidOperationException("no error");
                }
                catch (FluidNetworkException ex)
                {
                    if (ex.Kind != ErrorKind.InvalidInput)
                    {
                        throw new InvalidOperationException("wrong kind in thread");
                    }
                }
            }
        })).ToArray();
        Task.WaitAll(tasks);
    }

    private static void Slices()
    {
        double mix = FluidNetwork.NodeMix(new double[] { 1, 3 }, new double[] { 2, 6 });
        Check(Math.Abs(mix - 5.0) < 1e-12, $"node mix was {mix}");
        InpCounts c = FluidNetwork.InpCounts("[JUNCTIONS]\n"u8);
        Check(c.Pipes == 0, "counts");
        Check(FluidNetwork.Version.Length > 0, "version");
        Tank t = new(0, 1, 0, 2, 2);
        double area = FluidNetwork.TankArea(t);
        Check(Math.Abs(area - Math.PI) < 1e-12, $"area {area}");
    }
}
