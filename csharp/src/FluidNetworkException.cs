using System.Text;

namespace RiceMath.FluidNetwork;

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    InvalidInput = 1,
    Singular = 2,
    NoConvergence = 3,
    NoValue = 4,
    Parse = 5,
    NullPointer = 6,
    Panic = 7,
    Unknown = 8,
    InvalidStdDev = 9,
    UnavailableOutput = 10,
}

/// <summary>Raised when the C library rejects a call.</summary>
public sealed class FluidNetworkException : Exception
{
    internal FluidNetworkException(ErrorKind kind, int? argument, ulong? expected, ulong? found, ulong? index,
        double? expectedValue, double? foundValue, string field, string reason)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Argument = argument;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Position of the argument at fault, counted from 0, or null.</summary>
    public int? Argument { get; }

    /// <summary>The expected count or size, or null.</summary>
    public ulong? Expected { get; }

    /// <summary>The count or size found, or null.</summary>
    public ulong? Found { get; }

    /// <summary>The index of the item at fault, or null.</summary>
    public ulong? Index { get; }

    /// <summary>The expected value, or null.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The value found, or null.</summary>
    public double? FoundValue { get; }

    /// <summary>Name of the field at fault; empty when none.</summary>
    public string Field { get; }

    /// <summary>Short reason from the library; empty when none.</summary>
    public string Reason { get; }

    internal static FluidNetworkException InvalidStdDev(string input, double found) =>
        new(ErrorKind.InvalidStdDev, null, null, null, null, null, found, "std_dev",
            $"std_dev of {input} must be finite and not negative");

    internal static FluidNetworkException Unavailable(string output, string reason) =>
        new(ErrorKind.UnavailableOutput, null, null, null, null, null, null, output, reason);

    private static string Describe(ErrorKind kind, string field, string reason) =>
        $"{kind}" + (field.Length > 0 ? $" in {field}" : string.Empty) + (reason.Length > 0 ? $": {reason}" : string.Empty);

    internal static unsafe FluidNetworkException Create(int code, in ErrorDetail detail)
    {
        int raw = code & 0xFF;
        ErrorKind kind = raw >= 1 && raw <= 7 ? (ErrorKind)raw : ErrorKind.Unknown;
        int pos = (code >> 8) - 1;
        string field;
        string reason;
        fixed (byte* f = detail.Field)
        fixed (byte* r = detail.Reason)
        {
            field = Text(f, 32);
            reason = Text(r, 128);
        }

        uint set = detail.Set;
        return new FluidNetworkException(
            kind,
            pos >= 0 ? pos : null,
            (set & 1) != 0 ? detail.Expected : null,
            (set & 2) != 0 ? detail.Found : null,
            (set & 4) != 0 ? detail.Index : null,
            (set & 8) != 0 ? detail.ExpectedValue : null,
            (set & 16) != 0 ? detail.FoundValue : null,
            field,
            reason);
    }

    private static unsafe string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }
}
