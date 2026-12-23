using System.Runtime.InteropServices;

namespace RiceMath.FluidNetwork;

internal static unsafe partial class Native
{
    static Native() => Loader.Init();

    [LibraryImport(Lib, EntryPoint = "rm_fluidnetwork_version")]
    internal static partial IntPtr N_version();
}

public static partial class FluidNetwork
{
    /// <summary>The version text of the C library.</summary>
    public static string Version => Marshal.PtrToStringUTF8(Native.N_version()) ?? string.Empty;
}
