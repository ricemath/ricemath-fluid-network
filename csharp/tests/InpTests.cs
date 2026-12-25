using System.Text;
using RiceMath.FluidNetwork;

internal static partial class Program
{
    private static byte[] Utf8(string text) => Encoding.UTF8.GetBytes(text);

    // Given PUMPS and VALVES sections, when a row is read, then its fields match the text (test numbers).
    private static void InpRecords()
    {
        byte[] pumps = Utf8("[PUMPS]\nA N1 N2 head C1\nB N2 N3 power 7.5 speed 0.8\nC N1 N2 bogus 1");
        InpPump a = FluidNetwork.InpPumpRead(pumps, 0) ?? throw new InvalidOperationException("pump A missing");
        Check(a.Id == "A" && a.Node1 == "N1" && a.Node2 == "N2" && a.Curve == "C1" && !a.HasPower && a.Speed == 1.0, "pump A");
        InpPumpF32 b = FluidNetwork.InpPumpReadF32(pumps, 1) ?? throw new InvalidOperationException("pump B missing");
        Check(b.Id == "B" && b.HasPower && b.Power == 7.5f && Math.Abs(b.Speed - 0.8f) < 1e-6f, "pump B f32");
        Check(FluidNetwork.InpPumpRead(Utf8("[PUMPS]\nA N1 N2"), 1) is null, "pump absent");
        Check(Throws(() => FluidNetwork.InpPumpRead(pumps, 2)), "pump keyword error");

        byte[] valves = Utf8("[VALVES]\nV1 A B 300 prv 40\nV2 B C 200 TCV 2.5 0.3\nV3 B C 1 XXX 1");
        InpValve v = FluidNetwork.InpValveRead(valves, 1) ?? throw new InvalidOperationException("valve V2 missing");
        Check(v.Id == "V2" && v.Kind == 4 && v.Diameter == 200 && v.Setting == 2.5 && v.MinorLoss == 0.3, "valve V2");
        InpValveF32 w = FluidNetwork.InpValveReadF32(valves, 0) ?? throw new InvalidOperationException("valve V1 missing");
        Check(w.Kind == 0 && w.Setting == 40f && w.Node2 == "B", "valve V1 f32");
        Check(FluidNetwork.InpValveRead(Utf8("[VALVES]\nV A B 1 PRV 3"), 1) is null, "valve absent");
        Check(Throws(() => FluidNetwork.InpValveRead(Utf8("[VALVES]\nV A B 1 PRV"), 0)), "valve short row error");
    }

    private static bool Throws(Action run)
    {
        try
        {
            run();
        }
        catch (FluidNetworkException)
        {
            return true;
        }

        return false;
    }
}
