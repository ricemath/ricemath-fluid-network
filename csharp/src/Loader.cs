using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.FluidNetwork;

internal static class Loader
{
    internal const string Variable = "RICEMATH_FLUID_NETWORK_LIB";

    internal static void Init() => NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    internal static string FileName =>
        RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "ricemath_fluid_network_capi.dll" :
        RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "libricemath_fluid_network_capi.dylib" :
        "libricemath_fluid_network_capi.so";

    private static string PortableRid =>
        (RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "win" :
         RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "osx" : "linux") +
        (RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "-arm64" : "-x64");

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return IntPtr.Zero;
        }

        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out IntPtr h))
            {
                return h;
            }

            throw new DllNotFoundException($"The file named by {Variable} ({env}) cannot be loaded; expected file name {FileName}.");
        }

        foreach (string rid in new[] { RuntimeInformation.RuntimeIdentifier, PortableRid })
        {
            string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
            if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr p))
            {
                return p;
            }
        }

        if (NativeLibrary.TryLoad(name, assembly, path, out IntPtr s))
        {
            return s;
        }

        throw new DllNotFoundException($"The C library was not found. Set {Variable} to the full path of {FileName}, or install it where the system searches for libraries.");
    }
}
