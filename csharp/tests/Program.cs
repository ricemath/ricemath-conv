using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using RiceMath.Conv;

// Console test program: exit code 0 when every test passes, 1 on a failure.
// Generated parts: the Run, Scratch, Replay and Exact methods for f64 and f32.
internal static partial class Program
{
    // C functions with no C# method; each is named with its reason in csharp/README.md.
    private static readonly string[] NotExposed = { "rm_conv_error_kind", "rm_conv_error_kind_name", "rm_conv_gaussian_kernel_len_ratio", "rm_conv_gaussian_kernel_len_i64" };

    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--loader-child")
        {
            return LoaderChild();
        }

        string root = FindRoot();
        (string Name, Action Test)[] tests =
        {
            ("header coverage", () => Coverage(root)),
            ("f64 replay", () => Replay64(root)),
            ("f32 replay", () => Replay32(root)),
            ("exact replay", () => ExactReplay(root)),
            ("page example", () => PageExample(root)),
            ("baseline and peaks replay", () => BaselinePeaks(root)),
            ("errors", Errors),
            ("four threads", FourThreads),
            ("loader message", LoaderMessage),
        };
        int failures = 0;
        foreach ((string name, Action test) in tests)
        {
            try
            {
                test();
                Console.WriteLine("ok " + name);
            }
            catch (Exception e)
            {
                failures++;
                Console.Error.WriteLine("FAIL " + name + ": " + e);
            }
        }

        Console.WriteLine(failures == 0 ? "C# tests passed" : $"C# tests failed: {failures}");
        return failures == 0 ? 0 : 1;
    }

    private static string FindRoot()
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_conv.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("Run the tests inside the repository.");
    }

    private static void Require(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string name)
    {
        return string.Concat(name.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w.Substring(1)));
    }

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_conv.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        MethodInfo[] methods = typeof(Conv).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int seen = 0;
        foreach (Match m in Regex.Matches(header, @"\b(rm_conv_[a-z0-9_]+)\(([^;]*)\);"))
        {
            string symbol = m.Groups[1].Value;
            seen++;
            if (NotExposed.Contains(symbol))
            {
                Require(readme.Contains(symbol, StringComparison.Ordinal), symbol + " has no reason in csharp/README.md");
                continue;
            }

            string name = symbol.Substring("rm_conv_".Length);
            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string pascal = Pascal(f32 ? name.Substring(0, name.Length - 4) : name);
            bool found = f32
                ? methods.Any(method => method.Name == pascal && method.ToString()!.Contains("Single", StringComparison.Ordinal))
                    || methods.Any(method => method.Name == pascal + "F32")
                : methods.Any(method => method.Name == pascal);

            Require(found, "no C# method for " + symbol + " and no reason in the exception list");
        }

        Require(seen >= 60, "the header parser saw too few functions");
        Require(Regex.IsMatch(Conv.Version(), "^[0-9]+\\.[0-9]+\\.[0-9]+"), "version");
        Console.WriteLine($"C# header coverage: {seen} functions");
    }

    // Runs the calls of the example in csharp/README.md and compares the output block of the page.
    private static void PageExample(string root)
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md")).Replace("\r\n", "\n");
        int at = readme.IndexOf("Output:\n\n```text\n", StringComparison.Ordinal);
        Require(at >= 0, "the page has no output block");
        at += "Output:\n\n```text\n".Length;
        string expected = readme.Substring(at, readme.IndexOf("```", at, StringComparison.Ordinal) - at);

        double[] x = { 1, 2, 3, 4 };
        double[] k = { 0.5, 0.25 };
        double[] output = new double[Conv.OutputLen(x.Length, k.Length, 0)];
        long written = Conv.Convolve(x, k, 0, output);
        string actual = written + " " + string.Join(" ", Array.ConvertAll(output, v => v.ToString(CultureInfo.InvariantCulture))) + "\n";
        try
        {
            Conv.OutputLen(4, 2, 99);
            Require(false, "the example error did not occur");
        }
        catch (ConvException error)
        {
            actual += error.Kind + " " + error.Field + "\n" + error.Reason + "\n";
        }

        Require(actual == expected, "page output differs: " + actual);
    }

    private static double Number(string s)
    {
        return s switch
        {
            "nan" => double.NaN,
            "inf" => double.PositiveInfinity,
            "-inf" => double.NegativeInfinity,
            _ => double.Parse(s, CultureInfo.InvariantCulture),
        };
    }

    private static double[] Values(string s)
    {
        return s == "empty" || s == "-" ? Array.Empty<double>() : s.Split(',').Select(Number).ToArray();
    }

    private static int Mode(string s)
    {
        return s switch { "same" => 1, "valid" => 2, _ => 0 };
    }

    private static void Bound(double[] actual, string reference, string tolerance, string scales, bool f32, string routeX)
    {
        double[] expected = Values(reference);
        double[] scale = Values(scales);
        Require(actual.Length == expected.Length, "result length");
        double eps = Math.Pow(2, f32 ? -23 : -52);
        double tiny = f32 ? 1.17549435e-38 : 2.2250738585072014e-308;
        double factor = double.Parse(tolerance.Split(':')[1], CultureInfo.InvariantCulture);
        bool norm = tolerance.StartsWith("norm:", StringComparison.Ordinal);
        double error = 0;
        double divergence = 0;
        double[] x = routeX == "-" ? expected : Values(routeX);
        for (int i = 0; i < expected.Length; i++)
        {
            if (!double.IsFinite(expected[i]))
            {
                Require(double.IsNaN(expected[i]) ? double.IsNaN(actual[i]) : actual[i] == expected[i], "non-finite result");
                continue;
            }

            double b = factor * ((eps * scale[norm ? 0 : i]) + tiny);
            Require(double.IsFinite(actual[i]), "finite result");
            double d = Math.Abs(actual[i] - expected[i]);
            if (norm)
            {
                error = double.Hypot(error, d);
                divergence = double.Hypot(divergence, expected[i] - x[i]);
            }
            else
            {
                Require(d <= b, $"element bound: {d} > {b}");
                Require(!double.IsFinite(x[i]) || Math.Abs(actual[i] - x[i]) <= b + Math.Abs(x[i] - expected[i]), "route X element bound");
            }
        }

        if (norm)
        {
            double b = factor * ((eps * scale[0]) + tiny);
            Require(error <= b, $"norm bound: {error} > {b}");
            double dx = 0;
            for (int i = 0; i < expected.Length; i++)
            {
                if (double.IsFinite(expected[i]))
                {
                    dx = double.Hypot(dx, actual[i] - x[i]);
                }
            }

            Require(dx <= b + divergence, "route X norm bound");
        }
    }

    private static void ExactReplay(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "exact.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            rows += Exact64(f);
            rows += Exact32(f);
        }

        Require(rows > 1000, "too few exact rows");
        Console.WriteLine($"C# exact replay: {rows} rows");
    }

    private static string[][] DataRows(string root, string file, string function)
    {
        return File.ReadAllLines(Path.Combine(root, "tests", "data", file))
            .Where(line => !line.StartsWith('#'))
            .Select(line => line.Split('\t'))
            .Where(cols => cols[0] == function)
            .ToArray();
    }

    private static double[] BaselineValues(string text)
    {
        return text.Length == 0
            ? Array.Empty<double>()
            : text.Split(',').Select(v => double.Parse(v, System.Globalization.CultureInfo.InvariantCulture)).ToArray();
    }

    private static double Param(string[] row, int i)
    {
        return double.Parse(row[2 + i], System.Globalization.CultureInfo.InvariantCulture);
    }

    private static void BaselinePeaks(string root)
    {
        foreach (string[] r in DataRows(root, "baseline.tsv", "baseline_two_ranges"))
        {
            double[] x = BaselineValues(r[6]), y = BaselineValues(r[7]), want = BaselineValues(r[8]);
            double[] b = new double[x.Length], c = new double[x.Length];
            long n = Conv.BaselineTwoRanges(x, y, new[] { Param(r, 0), Param(r, 1) }, new[] { Param(r, 2), Param(r, 3) }, b, c);
            Require(n == x.Length, "baseline count");
            for (int i = 0; i < want.Length; i++)
            {
                Require(Math.Abs(b[i] - want[i]) <= 1e-12, "two ranges " + r[1]);
            }
        }

        foreach (string[] r in DataRows(root, "peaks.tsv", "find_peaks").Where(row => row[1] != "gauss"))
        {
            double[] x = BaselineValues(r[6]), y = BaselineValues(r[7]), want = BaselineValues(r[8]);
            double Opt(int i) => double.IsFinite(Param(r, i)) ? Param(r, i) : double.NaN;
            double[] limits = { Opt(3), Opt(1), Opt(2), double.NaN, Param(r, 0) };
            Peak[] peaks = new Peak[x.Length];
            nuint[] work = new nuint[8 * x.Length + 8];
            long n = Conv.FindPeaks(x, y, limits, peaks, work);
            Require(n * 10 == want.Length, "peak count " + r[1]);
            for (int i = 0; i < n; i++)
            {
                Require((double)peaks[i].Index == want[i * 10] && Math.Abs(peaks[i].Height - want[i * 10 + 2]) <= 1e-12, "peak " + r[1]);
            }
        }

        double[] ax = { 0, 1, 2, 3 };
        double[] bad = new double[4];
        ConvException e = Assert<ConvException>(() => Conv.BaselinePolynomial(ax, ax, 9, 0, bad, new double[4]));
        Require(e.Kind == ErrorKind.InvalidInput && e.Field == "degree", "bad degree: " + e.Message);
    }

    private static void Errors()
    {
        ConvException e = Assert<ConvException>(() => Conv.OutputLen(4, 2, 99));
        Require(e.Kind == ErrorKind.InvalidInput && e.Field == "mode" && e.Reason.Length > 0, "error kind and field: " + e.Message);
        Require(e.ArgumentPosition == 3, "argument position " + e.ArgumentPosition);
        double[] x = { 1, 2, 3, 4 };
        double[] k = { 0.5, 0.25 };
        ConvException small = Assert<ConvException>(() => Conv.Convolve(x, k, 0, new double[2]));
        Require(small.Kind == ErrorKind.InvalidInput, "short output: " + small.Message);
        ConvException empty = Assert<ConvException>(() => Conv.Convolve(ReadOnlySpan<double>.Empty, k, 0, new double[2]));
        Require(empty.Kind == ErrorKind.InvalidInput, "empty input: " + empty.Message);
        double[] output = new double[5];
        Require(Conv.Convolve(x, k, 0, output) == 5 && output[0] == 0.5 && output[4] == 1.0, "the process still works after errors");
        Assert<ArgumentOutOfRangeException>(() => Conv.OutputLen(-1, 2, 0));
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("expected " + typeof(T).Name);
    }

    private static void FourThreads()
    {
        Task[] tasks = Enumerable.Range(0, 4).Select(t => Task.Run(() =>
        {
            for (int round = 0; round < 200; round++)
            {
                double[] x = Enumerable.Range(0, 64).Select(i => (double)((i * (t + 3)) % 7) + round).ToArray();
                double[] k = { 1, -2, 0.5 };
                double[] output = new double[66];
                long written = Conv.Convolve(x, k, 0, output);
                Require(written == 66, "written");
                for (int n = 0; n < 66; n++)
                {
                    double sum = 0;
                    for (int j = 0; j < 3; j++)
                    {
                        int i = n - j;
                        if (i >= 0 && i < 64)
                        {
                            sum += x[i] * k[j];
                        }
                    }

                    Require(Math.Abs(sum - output[n]) < 1e-9, "thread result");
                }
            }
        })).ToArray();
        Task.WaitAll(tasks);
    }

    private static int LoaderChild()
    {
        try
        {
            Console.WriteLine(Conv.Version());
            return 1;
        }
        catch (DllNotFoundException e)
        {
            Console.WriteLine(e.Message);
            return 0;
        }
    }

    private static void LoaderMessage()
    {
        ProcessStartInfo info = new(Environment.ProcessPath!, "--loader-child") { RedirectStandardOutput = true };
        info.Environment["RICEMATH_CONV_LIB"] = "/nonexistent/none/ricemath_conv_capi.bad";
        using Process p = Process.Start(info)!;
        string text = p.StandardOutput.ReadToEnd();
        p.WaitForExit();
        Require(p.ExitCode == 0, "loader child: " + text);
        Require(text.Contains("RICEMATH_CONV_LIB", StringComparison.Ordinal) && text.Contains("ricemath_conv_capi", StringComparison.Ordinal), "loader message: " + text);
    }

    private static long Run64(string fn, double[] x, double[] k, int mode, double param, long block, ComplexF64[] scratch, double[] history, double[] output)
    {
        switch (fn)
        {
            case "convolve": return Conv.Convolve(x, k, mode, output);
            case "correlate": return Conv.Correlate(x, k, mode, output);
            case "fftconvolve": return Conv.Fftconvolve(x, k, mode, scratch, output);
            case "fftcorrelate": return Conv.Fftcorrelate(x, k, mode, scratch, output);
            case "oaconvolve": return Conv.Oaconvolve(x, k, mode, scratch, output);
            case "oacorrelate": return Conv.Oacorrelate(x, k, mode, scratch, output);
            case "convolve_auto": return Conv.ConvolveAuto(x, k, mode, scratch, output);
            case "correlate_auto": return Conv.CorrelateAuto(x, k, mode, scratch, output);
            case "circular_convolve": return Conv.CircularConvolve(x, k, output);
            case "circular_correlate": return Conv.CircularCorrelate(x, k, output);
            case "overlap_save": return Conv.OverlapSave(x, k, block, scratch, history, output);
            case "wiener_deconvolve": return Conv.WienerDeconvolve(x, k, param, scratch, output);
            default: throw new InvalidOperationException("unknown function " + fn);
        }
    }

    private static long Scratch64(string fn, int nx, int nk, long block)
    {
        long best = 0;
        Func<long>[] sizes =
        {
            () => fn == "wiener_deconvolve" ? Conv.WienerScratchLen(nx) : 0,
            () => fn == "overlap_save" ? Conv.StreamScratchLen(nk, block) : 0,
            () => Conv.FftScratchLen(nx, nk),
            () => Conv.OaScratchLen(nx, nk),
        };
        foreach (Func<long> size in sizes)
        {
            try
            {
                best = Math.Max(best, size());
            }
            catch (ConvException)
            {
                // An invalid fixture input is checked by the function under test.
            }
        }

        return best;
    }

    private static int Replay64(string root)
    {
        int rows = 0;
        string path = Path.Combine(root, "tests", "fixtures", "values.tsv");
        foreach (string line in File.ReadAllLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            if (f[2] != "r")
            {
                continue;
            }

            double[] xd = Values(f[5]);
            double[] kd = Values(f[6]);
            int nout = int.Parse(f[7], CultureInfo.InvariantCulture);
            double[] x = Array.ConvertAll(xd, v => (double)v);
            double[] k = Array.ConvertAll(kd, v => (double)v);
            double[] output = new double[nout];
            bool wiener = f[0] == "wiener_deconvolve";
            bool save = f[0] == "overlap_save";
            long block = save ? long.Parse(f[4], CultureInfo.InvariantCulture) : 0;
            double param = wiener ? (double)Number(f[4]) : 0;
            long nscratch = Scratch64(f[0], x.Length, k.Length, block);
            ComplexF64[] scratch = new ComplexF64[nscratch];
            double[] history = new double[Math.Max(0, k.Length - 1)];
            try
            {
                long written = Run64(f[0], x, k, Mode(f[3]), param, block, scratch, history, output);
                Require(f[8] == "-", $"{f[0]} {f[1]}: expected error {f[8]}");
                double[] actual = new double[written];
                for (int i = 0; i < actual.Length; i++)
                {
                    actual[i] = output[i];
                }

                Bound(actual, f[9], f[10], f[11], false, f[12]);
            }
            catch (ConvException e)
            {
                Require(f[8] == "InvalidInput:" + e.Field && e.Kind == ErrorKind.InvalidInput, $"{f[0]} {f[1]}: unexpected error {e.Message}");
            }

            rows++;
        }

        Require(rows > 100, "too few replay rows");
        Console.WriteLine($"C# f64 replay: {rows} rows at repository bounds");
        return rows;
    }

    private static int Exact64(string[] f)
    {
        string[] tokens = f[1].Split(',');
        ulong[] v = new ulong[tokens.Length];
        for (int i = 0; i < tokens.Length; i++)
        {
            v[i] = tokens[i] switch
            {
                "full" or "direct" => 0,
                "same" or "fft" => 1,
                "valid" or "overlap_add" => 2,
                _ => ulong.Parse(tokens[i], CultureInfo.InvariantCulture),
            };
        }

        if (v.Any(t => t > long.MaxValue))
        {
            return 0;
        }

        string got;
        try
        {
            long r = f[0] switch
            {
                "output_len" => Conv.OutputLen((long)v[0], (long)v[1], (int)v[2]),
                "fft_len" => Conv.FftLen((long)v[0], (long)v[1]),
                "fft_scratch_len" => Conv.FftScratchLen((long)v[0], (long)v[1]),
                "oa_block_len" => Conv.OaBlockLen((long)v[0], (long)v[1]),
                "oa_scratch_len" => Conv.OaScratchLen((long)v[0], (long)v[1]),
                "stream_scratch_len" => Conv.StreamScratchLen((long)v[0], (long)v[1]),
                "wiener_scratch_len" => Conv.WienerScratchLen((long)v[0]),
                "method_cost" => Conv.MethodCost((int)v[0], (long)v[1], (long)v[2], v[3] != 0),
                "choose_method" => Conv.ChooseMethod((long)v[0], (long)v[1], v[2] != 0, v[3] != 0),
                _ => throw new InvalidOperationException("unknown function " + f[0]),
            };
            got = f[0] == "choose_method" ? new[] { "direct", "fft", "overlap_add" }[r] : r.ToString(CultureInfo.InvariantCulture);
            Require(f[2] == "-" && got == f[3], $"{string.Join(' ', f)} got {got}");
        }
        catch (OverflowException)
        {
            // A length above long.MaxValue has no long form: the method throws and the fixture value is above the limit.
            Require(f[2] == "-" && ulong.Parse(f[3], CultureInfo.InvariantCulture) > long.MaxValue, $"{string.Join(' ', f)} overflow");
        }
        catch (ConvException e)
        {
            got = e.Kind == ErrorKind.NoValue ? "NoValue" : "InvalidInput:" + e.Field;
            Require(f[2] == got, $"{string.Join(' ', f)} got {got}");
        }

        return 1;
    }

    private static long Run32(string fn, float[] x, float[] k, int mode, float param, long block, ComplexF32[] scratch, float[] history, float[] output)
    {
        switch (fn)
        {
            case "convolve": return Conv.Convolve(x, k, mode, output);
            case "correlate": return Conv.Correlate(x, k, mode, output);
            case "fftconvolve": return Conv.Fftconvolve(x, k, mode, scratch, output);
            case "fftcorrelate": return Conv.Fftcorrelate(x, k, mode, scratch, output);
            case "oaconvolve": return Conv.Oaconvolve(x, k, mode, scratch, output);
            case "oacorrelate": return Conv.Oacorrelate(x, k, mode, scratch, output);
            case "convolve_auto": return Conv.ConvolveAuto(x, k, mode, scratch, output);
            case "correlate_auto": return Conv.CorrelateAuto(x, k, mode, scratch, output);
            case "circular_convolve": return Conv.CircularConvolve(x, k, output);
            case "circular_correlate": return Conv.CircularCorrelate(x, k, output);
            case "overlap_save": return Conv.OverlapSave(x, k, block, scratch, history, output);
            case "wiener_deconvolve": return Conv.WienerDeconvolve(x, k, param, scratch, output);
            default: throw new InvalidOperationException("unknown function " + fn);
        }
    }

    private static long Scratch32(string fn, int nx, int nk, long block)
    {
        long best = 0;
        Func<long>[] sizes =
        {
            () => fn == "wiener_deconvolve" ? Conv.WienerScratchLenF32(nx) : 0,
            () => fn == "overlap_save" ? Conv.StreamScratchLenF32(nk, block) : 0,
            () => Conv.FftScratchLenF32(nx, nk),
            () => Conv.OaScratchLenF32(nx, nk),
        };
        foreach (Func<long> size in sizes)
        {
            try
            {
                best = Math.Max(best, size());
            }
            catch (ConvException)
            {
                // An invalid fixture input is checked by the function under test.
            }
        }

        return best;
    }

    private static int Replay32(string root)
    {
        int rows = 0;
        string path = Path.Combine(root, "tests", "fixtures", "values_f32.tsv");
        foreach (string line in File.ReadAllLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            if (f[2] != "r")
            {
                continue;
            }

            double[] xd = Values(f[5]);
            double[] kd = Values(f[6]);
            int nout = int.Parse(f[7], CultureInfo.InvariantCulture);
            float[] x = Array.ConvertAll(xd, v => (float)v);
            float[] k = Array.ConvertAll(kd, v => (float)v);
            float[] output = new float[nout];
            bool wiener = f[0] == "wiener_deconvolve";
            bool save = f[0] == "overlap_save";
            long block = save ? long.Parse(f[4], CultureInfo.InvariantCulture) : 0;
            float param = wiener ? (float)Number(f[4]) : 0;
            long nscratch = Scratch32(f[0], x.Length, k.Length, block);
            ComplexF32[] scratch = new ComplexF32[nscratch];
            float[] history = new float[Math.Max(0, k.Length - 1)];
            try
            {
                long written = Run32(f[0], x, k, Mode(f[3]), param, block, scratch, history, output);
                Require(f[8] == "-", $"{f[0]} {f[1]}: expected error {f[8]}");
                double[] actual = new double[written];
                for (int i = 0; i < actual.Length; i++)
                {
                    actual[i] = output[i];
                }

                Bound(actual, f[9], f[10], f[11], true, f[12]);
            }
            catch (ConvException e)
            {
                Require(f[8] == "InvalidInput:" + e.Field && e.Kind == ErrorKind.InvalidInput, $"{f[0]} {f[1]}: unexpected error {e.Message}");
            }

            rows++;
        }

        Require(rows > 100, "too few replay rows");
        Console.WriteLine($"C# f32 replay: {rows} rows at repository bounds");
        return rows;
    }

    private static int Exact32(string[] f)
    {
        string[] tokens = f[1].Split(',');
        ulong[] v = new ulong[tokens.Length];
        for (int i = 0; i < tokens.Length; i++)
        {
            v[i] = tokens[i] switch
            {
                "full" or "direct" => 0,
                "same" or "fft" => 1,
                "valid" or "overlap_add" => 2,
                _ => ulong.Parse(tokens[i], CultureInfo.InvariantCulture),
            };
        }

        if (v.Any(t => t > long.MaxValue))
        {
            return 0;
        }

        string got;
        try
        {
            long r = f[0] switch
            {
                "output_len" => Conv.OutputLenF32((long)v[0], (long)v[1], (int)v[2]),
                "fft_len" => Conv.FftLenF32((long)v[0], (long)v[1]),
                "fft_scratch_len" => Conv.FftScratchLenF32((long)v[0], (long)v[1]),
                "oa_block_len" => Conv.OaBlockLenF32((long)v[0], (long)v[1]),
                "oa_scratch_len" => Conv.OaScratchLenF32((long)v[0], (long)v[1]),
                "stream_scratch_len" => Conv.StreamScratchLenF32((long)v[0], (long)v[1]),
                "wiener_scratch_len" => Conv.WienerScratchLenF32((long)v[0]),
                "method_cost" => Conv.MethodCostF32((int)v[0], (long)v[1], (long)v[2], v[3] != 0),
                "choose_method" => Conv.ChooseMethodF32((long)v[0], (long)v[1], v[2] != 0, v[3] != 0),
                _ => throw new InvalidOperationException("unknown function " + f[0]),
            };
            got = f[0] == "choose_method" ? new[] { "direct", "fft", "overlap_add" }[r] : r.ToString(CultureInfo.InvariantCulture);
            Require(f[2] == "-" && got == f[3], $"{string.Join(' ', f)} got {got}");
        }
        catch (OverflowException)
        {
            Require(f[2] == "-" && ulong.Parse(f[3], CultureInfo.InvariantCulture) > long.MaxValue, $"{string.Join(' ', f)} overflow");
        }
        catch (ConvException e)
        {
            got = e.Kind == ErrorKind.NoValue ? "NoValue" : "InvalidInput:" + e.Field;
            Require(f[2] == got, $"{string.Join(' ', f)} got {got}");
        }

        return 1;
    }
}
