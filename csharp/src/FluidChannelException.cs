using System.Text;

namespace RiceMath.FluidChannel;

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>An input is out of its range.</summary>
    OutOfRange = 2,

    /// <summary>The inputs have no answer.</summary>
    NoValue = 3,

    /// <summary>The solver did not converge.</summary>
    NoConvergence = 4,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 5,

    /// <summary>The library stopped a failure inside a call.</summary>
    Panic = 6,

    /// <summary>The library gave a kind that this binding does not know.</summary>
    UnknownError = 7,

    /// <summary>The C library file could not be loaded.</summary>
    LibraryNotFound = 8,

    /// <summary>An output of a call with measured inputs is unavailable.</summary>
    Unavailable = 9,
}

/// <summary>Thrown when the library rejects an input or cannot give a result.</summary>
public sealed class FluidChannelException : Exception
{
    /// <summary>Creates an exception.</summary>
    /// <param name="kind">The error kind.</param>
    /// <param name="field">The input at fault.</param>
    /// <param name="reason">The reason text.</param>
    /// <param name="position">The zero-based C parameter position, or -1.</param>
    public FluidChannelException(ErrorKind kind, string field, string reason, int position)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Field = field;
        Reason = reason;
        Position = position;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the name of the input at fault; empty when none.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text of the library; empty when none.</summary>
    public string Reason { get; }

    /// <summary>Gets the zero-based position of the C parameter at fault; -1 when none.</summary>
    public int Position { get; }

    /// <summary>Gets the expected count or size, when the library gave it.</summary>
    public ulong? Expected { get; init; }

    /// <summary>Gets the count or size found, when the library gave it.</summary>
    public ulong? Found { get; init; }

    /// <summary>Gets the index at fault, when the library gave it.</summary>
    public ulong? Index { get; init; }

    /// <summary>Gets the expected value, when the library gave it.</summary>
    public double? ExpectedValue { get; init; }

    /// <summary>Gets the value found, when the library gave it.</summary>
    public double? FoundValue { get; init; }

    internal static unsafe FluidChannelException From(int code, in NativeDetail detail)
    {
        int number = code & 255;
        var kind = number is >= 1 and <= 7 ? (ErrorKind)number : ErrorKind.UnknownError;
        int position = (code >> 8) - 1;
        string field;
        string reason;
        fixed (byte* f = detail.Field)
        fixed (byte* r = detail.Reason)
        {
            field = Text(f, 32);
            reason = Text(r, 128);
        }

        uint set = detail.Set;
        return new FluidChannelException(kind, field, reason, position)
        {
            Expected = (set & 1) != 0 ? detail.Expected : null,
            Found = (set & 2) != 0 ? detail.Found : null,
            Index = (set & 4) != 0 ? detail.Index : null,
            ExpectedValue = (set & 8) != 0 ? detail.ExpectedValue : null,
            FoundValue = (set & 16) != 0 ? detail.FoundValue : null,
        };
    }

    private static string Describe(ErrorKind kind, string field, string reason)
    {
        return kind + (field.Length == 0 ? string.Empty : ": " + field) + (reason.Length == 0 ? string.Empty : " " + reason);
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
