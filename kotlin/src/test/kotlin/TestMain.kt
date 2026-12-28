package com.ricemath.conv.kotlin

import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import java.util.concurrent.Executors
import kotlin.math.abs
import kotlin.math.hypot

// Tests of the Kotlin wrapper. Run: TestMainKt <coverage|replay|errors|page>.
// They replay the data of the Java tests with the same tolerances.

private val wrapper: Class<*> = Class.forName("com.ricemath.conv.kotlin.ConvKt")
private val replayed = HashSet<String>()
private const val HEADER = "capi/include/ricemath_conv.h"
private const val PAGE = "kotlin/README.md"
private const val NOT_HERE = "kotlin/not-in-this-package.tsv"
private val SINGLE_ONLY_NAMES = setOf(
    "fft_len", "fft_scratch_len", "oa_block_len", "oa_scratch_len", "stream_scratch_len",
    "wiener_scratch_len", "output_len", "choose_method", "method_cost", "u_work_len",
    "u3_work_len", "output_len_3d", "upfirdn_len", "resample_poly_len", "kaiser_filter_len",
    "savgol_coeffs_work_len", "savgol_filter_work_len", "baseline_asls_work_len",
    "find_peaks_work_len",
)

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(s: String): String {
    val p = s.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun javaName(name: String, f32: Boolean): String =
    camel(name) + if (f32 && name in SINGLE_ONLY_NAMES) "F32" else ""

private fun methods(): List<Method> = wrapper.declaredMethods.filter { !it.isSynthetic }

private fun findMethod(name: String, f32: Boolean): Method? {
    val wanted = javaName(name, f32)
    for (m in methods()) {
        if (m.name != wanted) continue
        val types = m.parameterTypes
        val single = types.any { it == FloatArray::class.java || it == Float::class.javaPrimitiveType }
        val floating = types.any {
            it == DoubleArray::class.java || it == Double::class.javaPrimitiveType ||
                it == FloatArray::class.java || it == Float::class.javaPrimitiveType
        }
        if (!floating || single == f32) return m
    }
    return null
}

private fun method(name: String, f32: Boolean): Method =
    findMethod(name, f32) ?: throw AssertionError("Missing method " + javaName(name, f32))

private fun headerSymbols(): List<String> {
    val text = Files.readString(Path.of(HEADER))
    return Regex("\\b(rm_conv_[a-z0-9_]+)\\(([^;]+)\\);").findAll(text).map { it.groupValues[1] }.distinct().toList()
}

private fun notHere(): Map<String, String> {
    val found = HashMap<String, String>()
    for (line in Files.readAllLines(Path.of(NOT_HERE))) {
        if (line.isBlank() || line.startsWith("#")) continue
        val cells = line.split("\t")
        require(cells.size == 2 && cells[1].isNotBlank(), "line without a reason in $NOT_HERE: $line")
        found[cells[0]] = cells[1]
    }
    return found
}

/** Given the C headers, when the names are read, then each has a wrapper or a reason line. */
private fun coverage() {
    val symbols = headerSymbols()
    require(symbols.isNotEmpty(), "the header parser found no function in $HEADER")
    val reasons = notHere()
    val missing = ArrayList<String>()
    for (symbol in symbols) {
        if (symbol in reasons) continue
        val full = symbol.substring(8)
        val f32 = full.endsWith("_f32")
        val m = findMethod(if (f32) full.dropLast(4) else full, f32)
        if (m == null) missing.add(symbol)
    }
    require(missing.isEmpty(), "no Kotlin call and no line in $NOT_HERE for: " + missing.joinToString(", "))
    val version = version()
    require(Regex("[0-9]+\\.[0-9]+\\.[0-9]+.*").matches(version), "version")
    for (code in 0..5) {
        require(errorKind(code).ordinal == code, "kind")
        require(errorKindName(code).isNotBlank(), "kind name")
    }
    println("Kotlin header coverage: ${symbols.size - reasons.size} calls, ${reasons.size} listed as not in this package")
}

private fun number(s: String): Double = when (s) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun values(s: String): DoubleArray =
    if (s == "empty" || s == "-") DoubleArray(0) else s.split(",").map(::number).toDoubleArray()

private fun cells(s: String): DoubleArray = if (s.isEmpty()) DoubleArray(0) else values(s)

private fun array(a: DoubleArray, f32: Boolean): Any =
    if (!f32) a.clone() else FloatArray(a.size) { a[it].toFloat() }

private fun mode(s: String): Int = when (s) { "same" -> 1; "valid" -> 2; else -> 0 }

private fun call(m: Method, args: Array<Any?>): Any? {
    replayed.add(m.name)
    try {
        return m.invoke(null, *args)
    } catch (e: InvocationTargetException) {
        val cause = e.cause
        if (cause is ConvException) throw cause
        throw AssertionError(m.toString(), cause)
    }
}

private fun bound(actual: DoubleArray, reference: String, tolerance: String, scales: String, f32: Boolean, routeX: String) {
    val expected = values(reference)
    val scale = values(scales)
    require(actual.size == expected.size, "result length")
    val eps = Math.scalb(1.0, if (f32) -23 else -52)
    val tiny = if (f32) java.lang.Float.MIN_NORMAL.toDouble() else java.lang.Double.MIN_NORMAL
    val factor = tolerance.split(":")[1].toDouble()
    val norm = tolerance.startsWith("norm:")
    var error = 0.0
    var divergence = 0.0
    val x = if (routeX == "-") expected else values(routeX)
    for (i in expected.indices) {
        if (!expected[i].isFinite()) {
            require(if (expected[i].isNaN()) actual[i].isNaN() else actual[i] == expected[i], "nonfinite result")
            continue
        }
        val b = factor * (eps * scale[if (norm) 0 else i] + tiny)
        require(actual[i].isFinite(), "finite result")
        val d = abs(actual[i] - expected[i])
        if (norm) {
            error = hypot(error, d)
            divergence = hypot(divergence, expected[i] - x[i])
        } else {
            require(d <= b, "element bound: $d > $b")
            require(!x[i].isFinite() || abs(actual[i] - x[i]) <= b + abs(x[i] - expected[i]), "route X element bound")
        }
    }
    if (norm) {
        val b = factor * (eps * scale[0] + tiny)
        require(error <= b, "norm bound: $error > $b")
        var dx = 0.0
        for (i in expected.indices) if (expected[i].isFinite()) dx = hypot(dx, actual[i] - x[i])
        require(dx <= b + divergence, "route X norm bound")
    }
}

private fun dataRows(file: String, function: String): List<List<String>> =
    Files.readAllLines(Path.of("tests/data/$file")).filter { !it.startsWith("#") }
        .map { it.split("\t") }.filter { it[0] == function }

private fun param(r: List<String>, i: Int): Double = number(r[2 + i])

/** Given the reference rows, when the Kotlin calls run, then they match within 1e-12. */
private fun baselinePeaks() {
    var rows = 0
    for (r in dataRows("baseline.tsv", "baseline_two_ranges")) {
        val x = cells(r[6]); val want = cells(r[8])
        val b = DoubleArray(x.size); val c = DoubleArray(x.size)
        val n = baselineTwoRanges(x, cells(r[7]), doubleArrayOf(param(r, 0), param(r, 1)),
            doubleArrayOf(param(r, 2), param(r, 3)), b, c)
        require(n == x.size.toLong(), "baseline count")
        for (i in want.indices) require(abs(b[i] - want[i]) <= 1e-12, "two ranges " + r[1])
        rows++
    }
    for (r in dataRows("peaks.tsv", "find_peaks")) {
        if (r[1] == "gauss") continue
        val x = cells(r[6]); val y = cells(r[7]); val want = cells(r[8])
        val limits = DoubleArray(5) { Double.NaN }
        limits[0] = param(r, 3); limits[1] = param(r, 1); limits[2] = param(r, 2); limits[4] = param(r, 0)
        for (i in 0 until 5) if (!limits[i].isFinite()) limits[i] = Double.NaN
        val peaks = arrayOfNulls<Peak>(x.size)
        val n = findPeaks(x, y, limits, peaks, LongArray(8 * x.size + 8))
        require(n * 10 == want.size.toLong(), "peak count " + r[1])
        for (i in 0 until n.toInt()) {
            val p = peaks[i]!!
            require(p.index == want[i * 10].toLong() && abs(p.height - want[i * 10 + 2]) <= 1e-12, "peak " + r[1])
        }
        if (n > 0) {
            require(peakSnr(peaks[0]!!, 2.0) > 0, "snr")
            require(peakArea(x, y, x[0], x[x.size - 1]).isFinite(), "area")
        }
        rows++
    }
    require(rows > 0, "no baseline or peak rows")
    val ax = doubleArrayOf(0.0, 1.0, 2.0, 3.0)
    try {
        baselinePolynomial(ax, ax, 9, 0, DoubleArray(4), DoubleArray(4))
        throw AssertionError("degree 9 accepted")
    } catch (e: ConvException) {
        require(e.message?.contains("degree") == true, "bad degree: " + e.message)
    }
    println("Kotlin baseline and peaks: $rows rows")
}

private fun replayValues(f32: Boolean) {
    var rows = 0
    val file = "tests/fixtures/values" + (if (f32) "_f32" else "") + ".tsv"
    for (line in Files.readAllLines(Path.of(file))) {
        if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue
        val f = line.split("\t")
        if (f[2] != "r") continue // The C header exposes real sample inputs only.
        val m = method(f[0], f32)
        val x = values(f[5]); val k = values(f[6])
        val out = array(DoubleArray(f[7].toInt()), f32)
        val nscratch: Long = try {
            when (f[0]) {
                "wiener_deconvolve" -> wienerScratchLen(x.size.toLong())
                "overlap_save" -> streamScratchLen(k.size.toLong(), f[4].toLong())
                else -> fftScratchLen(x.size.toLong(), k.size.toLong())
            }
        } catch (ignored: ConvException) { 0L } // The function itself checks invalid fixture input.
        val args = arrayOfNulls<Any>(m.parameterCount)
        for (i in args.indices) {
            args[i] = when (val p = m.parameters[i].name) {
                "x", "y" -> array(x, f32)
                "k" -> array(k, f32)
                "mode" -> mode(f[3])
                "out" -> out
                "scratch" -> array(DoubleArray(Math.toIntExact(2 * nscratch)), f32)
                "history" -> array(DoubleArray(maxOf(0, k.size - 1)), f32)
                "block" -> f[4].toLong()
                "snr" -> if (f32) number(f[4]).toFloat() else number(f[4])
                else -> throw AssertionError("Unexpected parameter $p")
            }
        }
        try {
            val written = Math.toIntExact((call(m, args) as Number).toLong())
            require(f[8] == "-", "expected error " + f[8])
            val actual = if (out is DoubleArray) out.copyOf(written)
            else DoubleArray(written) { (out as FloatArray)[it].toDouble() }
            bound(actual, f[9], f[10], f[11], f32, f[12])
        } catch (e: ConvException) {
            require(f[8] == "InvalidInput:" + e.detail().field && e.kind() == ConvErrorKind.INVALID_INPUT, "unexpected error $e")
        } catch (e: AssertionError) {
            throw AssertionError((if (f32) "f32 " else "f64 ") + f[0] + " " + f[1], e)
        }
        rows++
    }
    require(rows > 100, "no replay")
    println("Kotlin ${if (f32) "f32" else "f64"} replay: $rows rows at repository bounds")
}

private fun exact() {
    var rows = 0
    for (line in Files.readAllLines(Path.of("tests/fixtures/exact.tsv"))) {
        if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue
        val f = line.split("\t")
        val tokens = f[1].split(",")
        for (f32 in listOf(false, true)) {
            val m = method(f[0], f32)
            val types = m.parameterTypes
            val args = arrayOfNulls<Any>(tokens.size)
            for (i in args.indices) {
                val value: Long = when (tokens[i]) {
                    "full", "direct" -> 0L
                    "same", "fft" -> 1L
                    "valid", "overlap_add" -> 2L
                    else -> java.lang.Long.parseUnsignedLong(tokens[i])
                }
                args[i] = if (types[i] == Int::class.javaPrimitiveType) value.toInt() else value
            }
            try {
                val result = call(m, args) as Number
                val got = if (f[0] == "choose_method") listOf("direct", "fft", "overlap_add")[result.toInt()]
                else java.lang.Long.toUnsignedString(result.toLong())
                require(f[2] == "-" && got == f[3], "$line got $got")
                if (f[4] != "-") require(got == f[4], "exact route X")
            } catch (e: ConvException) {
                val got = if (e.kind() == ConvErrorKind.NO_VALUE) "NoValue" else "InvalidInput:" + e.detail().field
                require(f[2] == got, "$line got $e")
            }
            rows++
        }
    }
    println("Kotlin exact replay: $rows rows")
}

private fun element(a: Any, i: Int): Double = if (a is FloatArray) a[i].toDouble() else (a as DoubleArray)[i]

private fun uncertain(name: String, single: Boolean) {
    val x = doubleArrayOf(1.0, -2.0, 3.0); val k = doubleArrayOf(2.0, -0.5)
    val sd = doubleArrayOf(0.1, 0.2, 0.3); val sk = doubleArrayOf(0.05)
    val circular = name.startsWith("circular")
    val u = method(name + "_u", single); val plain = method(name, single)
    val n = if (circular) 3 else 4
    val output = array(DoubleArray(n), single); val deviation = array(DoubleArray(n), single)
    val args = arrayOfNulls<Any>(u.parameterCount)
    for (i in args.indices) args[i] = when (u.parameters[i].name) {
        "x" -> array(x, single); "k" -> array(k, single)
        "stdDev" -> array(sd, single); "stdDevK" -> array(sk, single)
        "mode" -> 0; "out" -> output; "outStd" -> deviation
        else -> array(DoubleArray(64), single)
    }
    require((call(u, args) as Number).toInt() == n, name)
    val expected = array(DoubleArray(n), single)
    val ordinary = arrayOfNulls<Any>(plain.parameterCount)
    for (i in ordinary.indices) ordinary[i] = when (plain.parameters[i].name) {
        "x" -> array(x, single); "k" -> array(k, single)
        "mode" -> 0; "out" -> expected; else -> array(DoubleArray(64), single)
    }
    call(plain, ordinary)
    require(if (single) (output as FloatArray).contentEquals(expected as FloatArray)
        else (output as DoubleArray).contentEquals(expected as DoubleArray), "$name value bits")
    for (t in 0 until n) {
        var variance = 0.0
        for (j in k.indices) {
            val index = if (circular) Math.floorMod(t + (if (name.endsWith("correlate")) j else -j), x.size) else t - j
            val tap = if (name.endsWith("correlate") && !circular) k.size - 1 - j else j
            if (index >= 0 && index < x.size) {
                variance += Math.pow(sd[index] * k[tap], 2.0) + Math.pow(x[index] * sk[0], 2.0) + Math.pow(sd[index] * sk[0], 2.0)
            }
        }
        val s = element(deviation, t)
        require(abs(s * s - variance) < (if (single) 1e-6 else 1e-13), "$name direct variance")
    }
    val sdIndex = u.parameters.indexOfFirst { it.name == "stdDev" }
    for (invalid in listOf(doubleArrayOf(-1.0), doubleArrayOf(Double.NaN), doubleArrayOf(Double.POSITIVE_INFINITY),
        doubleArrayOf(), doubleArrayOf(0.0, 0.0))) {
        args[sdIndex] = array(invalid, single)
        try { call(u, args); throw AssertionError("accepted invalid std_dev") }
        catch (e: ConvException) { require(e.detail().field == "std_dev", "$name error field") }
    }
    args[sdIndex] = array(doubleArrayOf(0.0), single)
    for (i in args.indices) if (u.parameters[i].name == "stdDevK") args[i] = array(doubleArrayOf(0.0), single)
    call(u, args)
    for (i in 0 until n) require(element(deviation, i) == 0.0, "zero uncertainty")
}

private fun expanded() {
    for (name in listOf("convolve", "correlate", "fftconvolve", "fftcorrelate", "oaconvolve", "oacorrelate",
        "circular_convolve", "circular_correlate")) {
        for (single in listOf(false, true)) uncertain(name, single)
    }
    for (n in intArrayOf(2, 33)) {
        val a = LongArray(n) { Long.MIN_VALUE / 16 }; val b = LongArray(n) { 17L }
        val low = LongArray(2 * n - 1); val high = LongArray(low.size)
        require(convolveExact(a, b, LongArray(exactScratchLen(n.toLong(), n.toLong()).toInt()), low, high) == low.size.toLong(), "integer count")
        for (i in low.indices) {
            val got = java.math.BigInteger.valueOf(high[i]).shiftLeft(64).add(java.math.BigInteger(java.lang.Long.toUnsignedString(low[i])))
            val want = java.math.BigInteger.valueOf(a[0]).multiply(java.math.BigInteger.valueOf(17L * minOf(i + 1, low.size - i)))
            require(got == want, "wide integer result")
        }
    }
    val out = DoubleArray(6)
    require(convolve3d(doubleArrayOf(1.0, -2.0, 3.0, 0.5), longArrayOf(1, 2, 2), doubleArrayOf(0.25, -0.5),
        longArrayOf(1, 1, 2), 0, out) == 6L, "volume count")
    println("Kotlin expanded: uncertainty bits, direct variances, invalid inputs, zero uncertainty, wide integers and volume passed")
}

/** Given the replay data, when every call runs, then each result agrees; a call with no data is named. */
private fun replay() {
    // These calls are checked by direct Kotlin code, not by the table-driven reflection.
    replayed.addAll(listOf("peakSnr", "peakArea", "baselinePolynomial", "convolveExact",
        "exactScratchLen", "convolve3d", "errorKind", "errorKindName", "version"))
    baselinePeaks(); replayValues(false); replayValues(true); exact(); expanded()
    val reasons = notHere()
    val unnamed = sortedSetOf<String>()
    for (symbol in headerSymbols()) {
        val full = symbol.substring(8)
        val f32 = full.endsWith("_f32")
        val m = findMethod(if (f32) full.dropLast(4) else full, f32)
        if (m != null && m.name !in replayed && symbol !in reasons) unnamed.add(m.name)
    }
    for (name in unnamed) println("NO-REPLAY-DATA $name: the data files have no row for this call")
}

private fun errors() {
    Executors.newFixedThreadPool(4).use { pool ->
        val futures = (0 until 4).map {
            pool.submit {
                repeat(100) {
                    val out = DoubleArray(4)
                    fftconvolve(doubleArrayOf(1.0, 2.0, 3.0), doubleArrayOf(1.0, 1.0), 0,
                        DoubleArray(fftScratchLen(3, 2).toInt() * 2), out)
                    require(out.contentEquals(doubleArrayOf(1.0, 3.0, 5.0, 3.0)), "thread result")
                    val untouched = doubleArrayOf(123.0)
                    try {
                        convolve(doubleArrayOf(1.0, 2.0), doubleArrayOf(1.0), out = untouched)
                        throw AssertionError("missing error")
                    } catch (e: ConvException) {
                        require(e.kind() == ConvErrorKind.INVALID_INPUT && e.detail().field == "out" &&
                            e.detail().reason.isNotEmpty() && e.position() > 0, "error details")
                        require(untouched[0] == 123.0, "failed call changed output")
                    }
                }
            }
        }
        futures.forEach { it.get() }
    }
    println("Kotlin four-thread and error checks passed")
}

private fun page() {
    val text = Files.readString(Path.of(PAGE))
    require(!text.lines().contains("<!-- package: in preparation -->"), "the page is marked in preparation")
    require(text.lines().contains("## Release notes"), "no Release notes")
    require(text.contains("<!-- functions:begin -->") && text.contains("<!-- functions:end -->"), "no markers")
    var names = 0
    for (name in methods().map { it.name }.distinct()) {
        require(text.contains("| `${name.removeSuffix("F32")}` |"), "function without a table line: $name")
        names++
    }
    require(names > 0, "no function")
    println("Kotlin page: $names function names have a table line")
}

fun main(args: Array<String>) {
    require(args.size == 1, "usage: TestMainKt coverage|replay|errors|page")
    when (args[0]) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw AssertionError("unknown test: ${args[0]}")
    }
}
