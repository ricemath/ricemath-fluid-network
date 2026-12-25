#nullable enable
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.FluidNetwork;

/// <summary>One pump of the PUMPS section. The text fields are copies.</summary>
public readonly record struct InpPump(string Id, string Node1, string Node2, string Curve, bool HasPower, double Power, double Speed);

/// <summary>One pump of the PUMPS section, single precision form.</summary>
public readonly record struct InpPumpF32(string Id, string Node1, string Node2, string Curve, bool HasPower, float Power, float Speed);

/// <summary>One valve of the VALVES section. Kind codes: 0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV, 5 GPV.</summary>
public readonly record struct InpValve(string Id, string Node1, string Node2, double Diameter, int Kind, double Setting, double MinorLoss);

/// <summary>One valve of the VALVES section, single precision form.</summary>
public readonly record struct InpValveF32(string Id, string Node1, string Node2, float Diameter, int Kind, float Setting, float MinorLoss);

internal static unsafe partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_fluidnetwork_inp_pump_read")]
    internal static unsafe partial int N_inp_pump_read(byte* text, nuint textLen, nuint index, byte* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidnetwork_inp_pump_read_f32")]
    internal static unsafe partial int N_inp_pump_read_f32(byte* text, nuint textLen, nuint index, byte* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidnetwork_inp_valve_read")]
    internal static unsafe partial int N_inp_valve_read(byte* text, nuint textLen, nuint index, byte* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidnetwork_inp_valve_read_f32")]
    internal static unsafe partial int N_inp_valve_read_f32(byte* text, nuint textLen, nuint index, byte* @out, ErrorDetail* detail);
}

public static partial class FluidNetwork
{
    private static unsafe string TextAt(byte* record, int offset)
    {
        byte* data = *(byte**)(record + offset);
        nuint length = *(nuint*)(record + offset + 8);
        return length == 0 ? string.Empty : Encoding.UTF8.GetString(data, checked((int)length));
    }

    /// <summary>Reads pump <paramref name="index"/> of the PUMPS section; null when there is no such pump.</summary>
    public static InpPump? InpPumpRead(ReadOnlySpan<byte> text, nuint index)
    {
        unsafe
        {
            ErrorDetail d = default;
            long* z = stackalloc long[2];
            byte* o = stackalloc byte[96];
            new Span<byte>(o, 96).Clear();
            fixed (byte* p = text)
            {
                int rc = Native.N_inp_pump_read(p == null ? (byte*)z : p, (nuint)text.Length, index, o, &d);
                if (rc != 0)
                {
                    throw FluidNetworkException.Create(rc, in d);
                }

                if (*(int*)o == 0)
                {
                    return null;
                }

                return new InpPump(TextAt(o, 8), TextAt(o, 24), TextAt(o, 40), TextAt(o, 56), *(int*)(o + 72) != 0, *(double*)(o + 80), *(double*)(o + 88));
            }
        }
    }

    /// <summary>Reads pump <paramref name="index"/> of the PUMPS section with the single precision function; null when there is no such pump.</summary>
    public static InpPumpF32? InpPumpReadF32(ReadOnlySpan<byte> text, nuint index)
    {
        unsafe
        {
            ErrorDetail d = default;
            long* z = stackalloc long[2];
            byte* o = stackalloc byte[96];
            new Span<byte>(o, 96).Clear();
            fixed (byte* p = text)
            {
                int rc = Native.N_inp_pump_read_f32(p == null ? (byte*)z : p, (nuint)text.Length, index, o, &d);
                if (rc != 0)
                {
                    throw FluidNetworkException.Create(rc, in d);
                }

                if (*(int*)o == 0)
                {
                    return null;
                }

                return new InpPumpF32(TextAt(o, 8), TextAt(o, 24), TextAt(o, 40), TextAt(o, 56), *(int*)(o + 72) != 0, *(float*)(o + 76), *(float*)(o + 80));
            }
        }
    }

    /// <summary>Reads valve <paramref name="index"/> of the VALVES section; null when there is no such valve.</summary>
    public static InpValve? InpValveRead(ReadOnlySpan<byte> text, nuint index)
    {
        unsafe
        {
            ErrorDetail d = default;
            long* z = stackalloc long[2];
            byte* o = stackalloc byte[96];
            new Span<byte>(o, 96).Clear();
            fixed (byte* p = text)
            {
                int rc = Native.N_inp_valve_read(p == null ? (byte*)z : p, (nuint)text.Length, index, o, &d);
                if (rc != 0)
                {
                    throw FluidNetworkException.Create(rc, in d);
                }

                if (*(int*)o == 0)
                {
                    return null;
                }

                return new InpValve(TextAt(o, 8), TextAt(o, 24), TextAt(o, 40), *(double*)(o + 56), *(int*)(o + 64), *(double*)(o + 72), *(double*)(o + 80));
            }
        }
    }

    /// <summary>Reads valve <paramref name="index"/> of the VALVES section with the single precision function; null when there is no such valve.</summary>
    public static InpValveF32? InpValveReadF32(ReadOnlySpan<byte> text, nuint index)
    {
        unsafe
        {
            ErrorDetail d = default;
            long* z = stackalloc long[2];
            byte* o = stackalloc byte[96];
            new Span<byte>(o, 96).Clear();
            fixed (byte* p = text)
            {
                int rc = Native.N_inp_valve_read_f32(p == null ? (byte*)z : p, (nuint)text.Length, index, o, &d);
                if (rc != 0)
                {
                    throw FluidNetworkException.Create(rc, in d);
                }

                if (*(int*)o == 0)
                {
                    return null;
                }

                return new InpValveF32(TextAt(o, 8), TextAt(o, 24), TextAt(o, 40), *(float*)(o + 56), *(int*)(o + 60), *(float*)(o + 64), *(float*)(o + 68));
            }
        }
    }
}
