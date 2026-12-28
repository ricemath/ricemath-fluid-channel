import com.ricemath.fluidchannel.FluidChannelException
import com.ricemath.fluidchannel.ErrorKind
import com.ricemath.fluidchannel.Culvert
import com.ricemath.fluidchannel.Reach
import com.ricemath.fluidchannel.Section
import com.ricemath.fluidchannel.kotlin.boxCulvert
import com.ricemath.fluidchannel.kotlin.circle
import com.ricemath.fluidchannel.kotlin.circularCulvert
import com.ricemath.fluidchannel.kotlin.flowArea
import com.ricemath.fluidchannel.kotlin.manningDischarge
import com.ricemath.fluidchannel.kotlin.measured
import com.ricemath.fluidchannel.kotlin.measuredRectangle
import com.ricemath.fluidchannel.kotlin.rectangle
import com.ricemath.fluidchannel.kotlin.reach
import com.ricemath.fluidchannel.kotlin.trapezoid
import com.ricemath.fluidchannel.kotlin.triangle
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import java.nio.file.Files
import java.nio.file.Path

private const val WRAPPERS = "com.ricemath.fluidchannel.kotlin.Wrappers"
private val SOURCE_DIR = Path.of("kotlin/src/main/kotlin/com/ricemath/fluidchannel/kotlin")

private fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun checkEqual(expected: Any?, actual: Any?, message: String) {
    check(expected == actual, "$message: expected $expected but found $actual")
}

/** Reads the C function names from the headers; fails when it finds none. */
private fun headerNames(): List<String> {
    val pattern = Regex("^[A-Za-z][^(\\n]*?\\b(rm_fluidchannel_[a-z0-9_]+)\\(", RegexOption.MULTILINE)
    val names = sortedSetOf<String>()
    for (file in listOf(
        "ricemath_fluidchannel.h",
        "ricemath_fluidchannel_expansion.h",
        "ricemath_fluid_channel_uncertain.h",
    )) {
        val text = Files.readString(Path.of("capi/include", file))
        pattern.findAll(text).forEach { names.add(it.groupValues[1]) }
    }
    check(names.isNotEmpty(), "the headers list no function")
    return names.toList()
}

private fun wrapperSources(): List<String> =
    Files.list(SOURCE_DIR).use { stream ->
        stream.filter { it.toString().endsWith(".kt") }.sorted().map { Files.readString(it) }.toList()
    }

private fun testCoverage() {
    val called = mutableSetOf<String>()
    for (text in wrapperSources()) {
        Regex("^// C: (.*)$", RegexOption.MULTILINE).findAll(text).forEach { m ->
            called.addAll(m.groupValues[1].split(",").map { it.trim() })
        }
    }
    val reasons = mutableMapOf<String, String>()
    for (line in Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))) {
        if (line.isBlank()) continue
        val cells = line.split("\t")
        check(cells.size == 2 && cells[1].isNotBlank(), "bad line in not-in-this-package.tsv: $line")
        reasons[cells[0]] = cells[1]
    }
    val headers = headerNames()
    val missing = headers.filter { it !in called && it !in reasons }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    val both = headers.filter { it in called && it in reasons }
    check(both.isEmpty(), "has a Kotlin call and a reason in not-in-this-package.tsv: $both")
    val unknown = (called + reasons.keys).filter { it !in headers }
    check(unknown.isEmpty(), "not a function of the headers: $unknown")
    println("coverage: ${called.size} functions have a call, ${reasons.size} have a reason")
}

private fun number(text: String): Double = when (text) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun camel(s: String): String {
    val p = s.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercaseChar() } }
}

private fun sectionOf(v: List<String>): Section = when (v[0]) {
    "rect" -> rectangle(width = number(v[1]))
    "trap" -> trapezoid(bottomWidth = number(v[1]), sideSlope = number(v[2]))
    "tri" -> triangle(sideSlope = number(v[1]))
    "circ" -> circle(diameter = number(v[1]))
    else -> throw IllegalArgumentException("section ${v[0]}")
}

private fun culvertOf(v: List<String>, a: List<String>): Culvert {
    val length = number(a[1])
    val n = number(a[2])
    val loss = number(a[3])
    return if (v[0] == "box") {
        boxCulvert(number(v[1]), number(v[2]), length, n, loss)
    } else {
        circularCulvert(number(v[1]), length, n, loss)
    }
}

private fun wrapperMethods(): List<Method> =
    Class.forName(WRAPPERS).methods.filter { Modifier.isStatic(it.modifiers) && !it.isSynthetic }

private fun isPlain(m: Method): Boolean =
    m.returnType == Double::class.javaPrimitiveType ||
        m.returnType == Float::class.javaPrimitiveType ||
        m.returnType == DoubleArray::class.java

private fun isFloat(m: Method): Boolean = m.parameterTypes.any { it == Float::class.javaPrimitiveType }

private fun findMethod(name: String, f32: Boolean): Method =
    wrapperMethods().firstOrNull { isPlain(it) && it.name == name && isFloat(it) == f32 }
        ?: throw IllegalStateException("no function $name${if (f32) " (float)" else ""}")

private fun convert(type: Class<*>, v: Double): Any =
    if (type == Float::class.javaPrimitiveType) v.toFloat() else v

private fun argumentsOf(m: Method, function: String, variant: String, a: List<String>): Array<Any> {
    val parts = variant.split("@")[0].split("/")
    val types = m.parameterTypes
    val out = mutableListOf<Any>()
    var next = 0
    if (function.startsWith("culvert_")) {
        out.add(culvertOf(parts, a))
        out.add(convert(types[1], number(a[0])))
        next = 4
        for (i in 2 until types.size) {
            out.add(convert(types[i], number(a[next++])))
        }
        return out.toTypedArray()
    }
    for (t in types) {
        when (t) {
            Section::class.java -> out.add(sectionOf(parts))
            Reach::class.java -> {
                val r = DoubleArray(5) { number(a[next++]) }
                out.add(reach(r[0], r[1], r[2], r[3], r[4]))
            }
            Int::class.javaPrimitiveType -> out.add(variant.split("@")[1].toInt())
            else -> out.add(convert(t, number(a[next++])))
        }
    }
    return out.toTypedArray()
}

private class Counts(var values: Int = 0, var errors: Int = 0, val seen: MutableSet<String> = mutableSetOf())

private fun replayRow(c: List<String>, f32: Boolean, counts: Counts, file: String) {
    val eps = if (f32) Math.ulp(1.0f).toDouble() else Math.ulp(1.0)
    val function = c[0]
    val a = c.subList(2, 10)
    val m = findMethod(camel(function), f32)
    val args = argumentsOf(m, function, c[1], a)
    val label = "$file $function ${c[1]} ${a.joinToString(",")}"
    var result: Any? = null
    var error: FluidChannelException? = null
    try {
        result = m.invoke(null, *args)
    } catch (e: InvocationTargetException) {
        error = e.cause as? FluidChannelException ?: throw e
    }
    counts.seen.add(m.name + if (f32) "/f32" else "")
    if (c[10] != "-") {
        val want = c[10].split(":")
        check(error != null, "$label: expected error ${c[10]}")
        val kind = want[0].replace(Regex("([a-z])([A-Z])"), "$1_$2").uppercase()
        checkEqual(kind, error!!.kind().name, "$label kind")
        if (want.size > 1) checkEqual(want[1], error.field(), "$label field")
        counts.errors++
    } else if (c[11] != "-") {
        check(error == null, "$label: unexpected error $error")
        val got = (result as Number).toDouble()
        val expected = number(c[11])
        val tolerance = number(c[14]) * eps * number(c[13])
        check(
            Math.abs(got - expected) <= tolerance,
            "$label: got $got expected $expected tolerance $tolerance",
        )
        counts.values++
    }
}

private fun replayFile(file: Path, f32: Boolean, counts: Counts) {
    for (line in Files.readAllLines(file)) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        replayRow(line.split("\t"), f32, counts, file.fileName.toString())
    }
}

private fun testReplay() {
    val dir = Path.of(System.getProperty("fixtures.dir", "tests/fixtures"))
    val counts = Counts()
    replayFile(dir.resolve("values.tsv"), false, counts)
    replayFile(dir.resolve("values_f32.tsv"), true, counts)
    check(counts.values > 1000 && counts.errors > 100, "too few rows replayed: ${counts.values}/${counts.errors}")
    val without = wrapperMethods().filter { isPlain(it) }
        .map { it.name + if (isFloat(it)) "/f32" else "" }
        .distinct().filter { it !in counts.seen }.sorted()
    for (name in without) {
        println("no replay data: $name (reason: the data files have no row for this function)")
    }
    println("replay: ${counts.values} values and ${counts.errors} errors agree")
}

private fun testErrors() {
    val section = rectangle(width = 3.0)
    val e = runCatching { flowArea(section, depth = 0.0) }.exceptionOrNull()
    check(e is FluidChannelException, "flowArea with depth 0 must throw FluidChannelException")
    e as FluidChannelException
    checkEqual(ErrorKind.INVALID_INPUT, e.kind(), "kind")
    checkEqual("depth", e.field(), "field")
    checkEqual("must be greater than 0", e.reason(), "reason")
    checkEqual(1, e.position(), "position")
    val bad = runCatching { measured(1.0, stdDev = -1.0) }.exceptionOrNull()
    check(bad is FluidChannelException, "a negative standard deviation must throw")
    checkEqual("std_dev", (bad as FluidChannelException).field(), "field of the measured error")
    val plain = manningDischarge(section, depth = 1.0, n = 0.03, slope = 0.001)
    checkEqual(plain, manningDischarge(section, 1.0, 0.03, 0.001, 1.0), "default k")
    val single = manningDischarge(section, depth = 1.0f, n = 0.03f, slope = 0.001f)
    checkEqual(single, manningDischarge(section, 1.0f, 0.03f, 0.001f, 1.0f), "default k as float")
    val reading = flowArea(measuredRectangle(measured(3.0)), depth = measured(0.5, stdDev = 0.01))
    checkEqual(flowArea(section, depth = 0.5), reading.value, "measured value equals plain value")
    check(reading.stdDev > 0.0, "the standard deviation must be above 0")
    println("errors: ok")
}

private fun testPage() {
    val page = Files.readString(Path.of("kotlin/README.md"))
    check("<!-- package: in preparation -->" !in page, "the page still says in preparation")
    for (word in listOf("Maven Central", "Packagist", "NuGet", "Swift package index")) {
        check("is on $word" !in page && "on $word." !in page, "the page names $word as a source")
    }
    val start = page.indexOf("<!-- functions:start -->")
    val end = page.indexOf("<!-- functions:end -->")
    check(start in 0 until end, "the page has no function markers")
    val block = page.substring(start, end)
    val names = wrapperSources().flatMap { text ->
        Regex("^fun (\\w+)\\(", RegexOption.MULTILINE).findAll(text).map { it.groupValues[1] }.toList()
    }.distinct()
    val missing = names.filter { "| `$it` |" !in block }
    // The helper functions of Support.kt are described in the text, not in the table.
    val helpers = Regex("^fun (\\w+)\\(", RegexOption.MULTILINE)
        .findAll(Files.readString(SOURCE_DIR.resolve("Support.kt")))
        .map { it.groupValues[1] }.toSet()
    val absent = missing.filter { it !in helpers && it != "reading" }
    check(absent.isEmpty(), "the table of the page has no line for: $absent")
    println("page: ok")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> testCoverage()
        "replay" -> testReplay()
        "errors" -> testErrors()
        "page" -> testPage()
        else -> throw IllegalArgumentException("unknown test: $name (use coverage, replay, errors or page)")
    }
}
