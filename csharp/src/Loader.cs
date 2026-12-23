using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.FluidChannel;

internal static class Loader
{
    internal const string Variable = "RICEMATH_FLUID_CHANNEL_LIB";

    private static int installed;

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_fluid_channel_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_fluid_channel_capi.dylib" : "libricemath_fluid_channel_capi.so";
    }

    internal static void Install()
    {
        if (Interlocked.Exchange(ref installed, 1) == 0)
        {
            NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
        }
    }

    internal static string Message()
    {
        return "cannot load the C library: set the environment variable " + Variable + " to the file " + FileName() + ", or place that file where the system finds libraries";
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out IntPtr handle))
            {
                return handle;
            }

            throw new FluidChannelException(ErrorKind.LibraryNotFound, Variable, "names a file that cannot be loaded: " + file + "; expected " + FileName(), -1);
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", FileName());
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr packagedHandle))
        {
            return packagedHandle;
        }

        if (NativeLibrary.TryLoad(FileName(), assembly, path, out IntPtr systemHandle))
        {
            return systemHandle;
        }

        throw new FluidChannelException(ErrorKind.LibraryNotFound, Variable, Message(), -1);
    }
}
