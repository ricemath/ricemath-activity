// Copyright (c) 2026 Kevin J. Rice
import com.ricemath.activity.Activity
import com.ricemath.activity.ActivityException
import com.ricemath.activity.MeasuredResult
import com.ricemath.activity.kotlin.ErrorKind
import com.ricemath.activity.kotlin.bubblePressure
import com.ricemath.activity.kotlin.dewPressure
import com.ricemath.activity.kotlin.errorKind
import com.ricemath.activity.kotlin.errorKindName
import com.ricemath.activity.kotlin.margulesGibbsExcess
import com.ricemath.activity.kotlin.margulesGibbsExcessPropagate
import com.ricemath.activity.kotlin.measured
import com.ricemath.activity.kotlin.version
import com.ricemath.activity.kotlin.wilsonLnGamma
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method

private const val FACADE = "com.ricemath.activity.kotlin.ActivityFunctionsKt"
private const val PREFIX = "rm_activity_"
private val HEADERS = listOf("capi/include/ricemath_activity.h", "capi/include/ricemath_activity_uncertain.h")
private val NAMES = listOf(
    "margulesLnGamma", "margulesGibbsExcess", "vanLaarLnGamma", "vanLaarGibbsExcess",
    "wilsonLnGamma", "wilsonGibbsExcess", "nrtlLnGamma", "nrtlGibbsExcess",
    "uniquacLnGamma", "uniquacGibbsExcess", "regularLnGamma", "regularGibbsExcess",
    "regularFloryHugginsLnGamma", "regularFloryHugginsGibbsExcess", "unifacLnGamma",
    "unifacGibbsExcess", "unifacDortmundLnGamma", "unifacDortmundGibbsExcess",
    "unifacWorkLen", "margulesLnGammaDx", "margulesStability", "vanLaarLnGammaDx",
    "vanLaarStability", "nrtlLnGammaDn", "regularLnGammaDn", "regularFloryHugginsLnGammaDn",
    "uniquacLnGammaDn", "bubblePressure", "dewPressure", "dhllLnGamma", "edhLnGamma",
    "daviesLnGamma", "pitzerLnGamma", "pitzerOsmoticCoefficient",
)

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun camel(snake: String): String {
    val words = snake.split("_")
    return words[0] + words.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

/** The C export names in the headers, read when the test runs: C name to Kotlin name. */
private fun exports(): Map<String, String> {
    val found = LinkedHashMap<String, String>()
    val pattern = Regex("""\b${PREFIX}(\w+)\s*\(""")
    for (header in HEADERS) {
        for (match in pattern.findAll(File(header).readText())) {
            val c = match.groupValues[1]
            found[c] = camel(c.replace("_f32", "").removeSuffix("_u"))
        }
    }
    if (found.isEmpty()) fail("no function found in the C headers")
    return found
}

private fun excluded(): Map<String, String> =
    File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.associate {
        val parts = it.split("\t")
        if (parts.size != 2 || parts[1].isBlank()) fail("bad line in not-in-this-package.tsv: $it")
        parts[0].removePrefix(PREFIX) to parts[1]
    }

private fun facade(): Class<*> = Class.forName(FACADE)

private fun coverage() {
    val skip = excluded()
    val source = File("kotlin/src/main/kotlin/com/ricemath/activity/kotlin/ActivityFunctions.kt").readText()
    val methods = facade().methods
    var count = 0
    for ((c, name) in exports()) {
        if (c in skip) continue
        val single = c.contains("_f32")
        val present = methods.any { m ->
            m.name == name && (!single || m.parameterTypes.any { it == Float::class.javaPrimitiveType ||
                it == FloatArray::class.java || it.simpleName.endsWith("F32") })
        }
        if (!present || !source.contains("Activity.$name(")) fail("Missing wrapper and no reason in not-in-this-package.tsv: $PREFIX$c")
        count++
    }
    println("coverage: $count functions have a wrapper, ${skip.size} have a reason PASS")
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    if (text.contains("package: in preparation")) fail("the page still says in preparation")
    for (need in listOf("Java 22", "Android", "## Release notes", "## Example", "```kotlin", "```text", "ActivityException")) {
        if (!text.contains(need)) fail("the page lacks: $need")
    }
    val skip = excluded()
    for ((c, name) in exports()) {
        if (c in skip) continue
        if (!text.contains("`$name`")) fail("the page has no line for $PREFIX$c ($name)")
    }
    for (c in skip.keys) {
        if (!text.contains("`${camel(c)}`") && !text.contains("`$c`")) fail("the page does not name the excluded function $c")
    }
    println("page: every function has a line on the page PASS")
}

private fun errors() {
    try {
        margulesGibbsExcess(1.0, 1.0, -0.1)
        fail("no error for x1 = -0.1")
    } catch (e: ActivityException) {
        if (e.kind != ErrorKind.INVALID_INPUT || e.field != "x1") fail("wrong error: $e")
    }
    try {
        measured(1.0, -1.0)
        fail("no error for a negative standard deviation")
    } catch (e: ActivityException) {
        if (e.kind != ErrorKind.BAD_STD_DEV) fail("wrong error kind: $e")
    }
    val plain = margulesGibbsExcess(1.3, 0.7, 0.35)
    val result = margulesGibbsExcess(measured(1.3, 0.01), measured(0.7, 0.01), measured(0.35, 0.01))
    if (result.value().toRawBits() != plain.toRawBits()) fail("measured value differs from the plain call")
    if (result.stdDev() <= 0.0 || result.gradient().size != 3) fail("no standard deviation or gradient")
    val exact = margulesGibbsExcess(measured(1.3), measured(0.7), measured(0.35))
    if (exact.stdDev() != 0.0) fail("exact inputs must give a zero standard deviation")
    val near = margulesGibbsExcess(measured(1.3, 0.01), measured(0.7, 0.01), measured(0.005, 0.01))
    if (near.warnings().isEmpty()) fail("an input near its limit gives a warning")
    val propagated = margulesGibbsExcessPropagate(doubleArrayOf(1.3, 0.7, 0.35), doubleArrayOf(0.01, 0.01, 0.01))
    if (propagated.size != 1 || propagated[0].value().toRawBits() != plain.toRawBits()) fail("propagate with the default correlation")
    val gone = MeasuredResult(0.0, 0.0, DoubleArray(0), listOf(), "a jump")
    if (gone.isAvailable) fail("an unavailable result is available")
    try {
        gone.value()
        fail("reading an unavailable result must throw")
    } catch (e: ActivityException) {
        if (e.kind != ErrorKind.UNAVAILABLE) fail("wrong kind for an unavailable result: $e")
    }
    if (errorKindName(ErrorKind.INVALID_INPUT).isEmpty() || errorKind(0) != ErrorKind.OK) fail("error kind helpers")
    if (version().isEmpty()) fail("empty version")
    println("errors: error kinds, standard deviations and notes PASS")
}

// ---- replay of the reference calls of the Java tests ----

private fun decode(text: String): DoubleArray =
    if (text == "-") DoubleArray(0) else text.split(",").map { Double.fromBits(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()

private class Cursor(text: String, val single: Boolean) {
    val values = decode(text)
    var position = 0
    fun next(): Double = values[position++]
    fun scalar(): Any = if (single) next().toFloat() else next()
    fun vector(v: DoubleArray): Any = if (single) FloatArray(v.size) { v[it].toFloat() } else v
    fun raw(): DoubleArray {
        val length = next().toInt()
        val out = values.copyOfRange(position, position + length)
        position += length
        return out
    }
    fun array(): Any = vector(raw())
    fun rest(): Any {
        val out = values.copyOfRange(position, values.size)
        position = values.size
        return vector(out)
    }
    fun record(name: String, vararg args: Any): Any {
        val type = Class.forName("com.ricemath.activity.Activity\$" + name + (if (single) "F32" else ""))
        return type.constructors[0].newInstance(*args)
    }
    fun interaction(): Any = record("Interaction", next().toLong(), array(), array(), array(), array())
    fun model(number: Int): Any {
        if (number in 14..17) {
            val n = next().toLong()
            val m = next().toLong()
            val r = array()
            val q = array()
            val main = raw().map { it.toLong() }.toLongArray()
            val groups = record("Groups", n, m, r, q, main, array())
            return record("Unifac", groups, interaction())
        }
        if (number in 10..13 || number == 24 || number == 25) return record("Regular", array(), array())
        if (number == 8 || number == 9 || number == 26) {
            val r = array()
            val q = array()
            return record("Uniquac", interaction(), r, q)
        }
        val table = interaction()
        return if (number == 6 || number == 7 || number == 23) record("Nrtl", table, array()) else table
    }
}

private fun arguments(number: Int, c: Cursor): Array<Any> {
    val args = ArrayList<Any>()
    if (number == 18) {
        args.add(c.next().toLong())
        args.add(c.next().toLong())
    } else if (number <= 3 || number in 19..22 || number >= 29) {
        while (c.position < c.values.size) args.add(c.scalar())
    } else if (number == 27 || number == 28) {
        args.add(c.array())
        args.add(c.array())
        if (c.next() != 0.0) fail("Unknown callback slot")
        if (c.single) args.add(Activity.ActivityCallbackF32 { _, out -> out.fill(Float.NaN) })
        else args.add(Activity.ActivityCallback { _, out -> out.fill(Double.NaN) })
    } else {
        args.add(c.model(number))
        args.add(c.scalar())
        args.add(c.rest())
    }
    if (c.position != c.values.size) fail("Unused input slots")
    return args.toTypedArray()
}

private fun boxed(type: Class<*>): Class<*> = when (type) {
    Float::class.javaPrimitiveType -> Float::class.javaObjectType
    Double::class.javaPrimitiveType -> Double::class.javaObjectType
    Long::class.javaPrimitiveType -> Long::class.javaObjectType
    else -> type
}

private fun method(name: String, args: Array<Any>): Method =
    facade().methods.firstOrNull { m ->
        m.name == name && m.parameterCount == args.size &&
            m.parameterTypes.indices.all { boxed(m.parameterTypes[it]).isInstance(args[it]) }
    } ?: fail("No overload for $name")

private fun flatten(value: Any?): DoubleArray = when (value) {
    is Number -> doubleArrayOf(value.toDouble())
    is DoubleArray -> value
    is FloatArray -> DoubleArray(value.size) { value[it].toDouble() }
    is Activity.Pressure -> doubleArrayOf(value.pressure()) + value.fractions()
    is Activity.PressureF32 -> doubleArrayOf(value.pressure().toDouble()) + flatten(value.fractions())
    else -> fail("Unknown output type")
}

private fun replayResults(path: String) {
    val lines = File(path).readLines()
    val covered = HashSet<String>()
    var count = 0
    for (line in lines) {
        if (line.startsWith("END ")) continue
        val row = line.split("\t")
        if (row.size != 8 || row[0] != "R") fail("Bad reference row")
        val single = row[1] == "f32"
        val number = row[2].toInt()
        val wanted = row[6].toInt()
        val input = arguments(number, Cursor(row[4], single))
        val m = method(NAMES[number], input)
        try {
            val got = flatten(m.invoke(null, *input))
            val expected = decode(row[5])
            if (wanted != 0 || got.size != expected.size) fail("Status or shape")
            for (i in got.indices) {
                if (got[i].toRawBits() != expected[i].toRawBits()) {
                    fail("${NAMES[number]} ${row[1]} case ${row[3]} index $i: ${got[i]} != ${expected[i]}")
                }
            }
        } catch (ex: InvocationTargetException) {
            val error = ex.cause as? ActivityException ?: throw ex
            val field = error.field.ifEmpty { "-" }
            if (error.kind.ordinal != wanted || field != row[7]) fail("${NAMES[number]} case ${row[3]}: $error")
        }
        covered.add("${row[1]}:$number")
        count++
    }
    if (lines.last() != "END $count") fail("Reference count")
    for (i in NAMES.indices) {
        if (!covered.contains("f64:$i") || (i < 29 && !covered.contains("f32:$i"))) fail("Uncovered reference function ${NAMES[i]}")
    }
    val replayed = NAMES.toSet()
    for (name in exports().values.toSortedSet()) {
        if (name !in replayed) println("replay: no replay data for $name: the reference stream has no call for it")
    }
    println("replay: $count calls match the reference bits and errors PASS")
}

private fun numbers(text: String): DoubleArray =
    if (text == "-") DoubleArray(0) else text.split(",").map {
        when (it) {
            "nan" -> Double.NaN
            "inf" -> Double.POSITIVE_INFINITY
            "-inf" -> Double.NEGATIVE_INFINITY
            else -> it.toDouble()
        }
    }.toDoubleArray()

private fun floats(v: DoubleArray) = FloatArray(v.size) { v[it].toFloat() }

private fun pressure(row: List<String>, model: Map<String, DoubleArray>, single: Boolean): DoubleArray {
    val empty = DoubleArray(0)
    val n = model.getValue("n")[0].toLong()
    val t = row[2].toDouble()
    val input = numbers(row[3])
    val psat = model.getValue("psat")
    val dew = row[0] == "dew_pressure"
    val a = model["a"] ?: empty
    val b = model["b"] ?: empty
    val e = model["e"] ?: empty
    val f = model["f"] ?: empty
    if (single) {
        val table = Activity.InteractionF32(n, floats(a), floats(b), floats(e), floats(f))
        val callback = Activity.ActivityCallbackF32 { x, out -> wilsonLnGamma(table, t.toFloat(), x).copyInto(out) }
        val p = if (dew) dewPressure(floats(psat), floats(input), callback) else bubblePressure(floats(psat), floats(input), callback)
        return doubleArrayOf(p.pressure().toDouble()) + flatten(p.fractions())
    }
    val table = Activity.Interaction(n, a, b, e, f)
    val callback = Activity.ActivityCallback { x, out -> wilsonLnGamma(table, t, x).copyInto(out) }
    val p = if (dew) dewPressure(psat, input, callback) else bubblePressure(psat, input, callback)
    return doubleArrayOf(p.pressure()) + p.fractions()
}

private fun replayPressure() {
    val cases = HashMap<String, HashMap<String, DoubleArray>>()
    for (line in File("tests/fixtures/cases.tsv").readLines()) {
        if (line.startsWith("#") || line.startsWith("case")) continue
        val row = line.split("\t")
        cases.getOrPut(row[0]) { HashMap() }[row[1]] = numbers(row[2])
    }
    var count = 0
    for (single in listOf(false, true)) {
        val cache = HashMap<String, DoubleArray>()
        val path = "tests/fixtures/" + (if (single) "values_f32.tsv" else "values.tsv")
        for (line in File(path).readLines()) {
            if (!line.startsWith("bubble_pressure\t") && !line.startsWith("dew_pressure\t")) continue
            val row = line.split("\t")
            if (row[5] != "-") continue
            val key = row.subList(0, 4).joinToString("\t")
            val result = cache.getOrPut(key) { pressure(row, cases.getValue(row[1]), single) }
            val got = result[row[4].toInt()]
            val want = row[6].toDouble()
            val ulp = if (single) Math.ulp(1.0f).toDouble() else Math.ulp(1.0)
            val bound = row[8].toDouble() * ulp * row[7].toDouble()
            if (!got.isFinite() || Math.abs(got - want) > bound) fail("$path: $line got=$got bound=$bound")
            count++
        }
    }
    if (count < 400) fail("Incomplete pressure data: $count")
    println("replay: $count pressure values at the recorded tolerances PASS")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "errors" -> errors()
        "page" -> page()
        "replay" -> {
            replayResults(args.getOrNull(1) ?: fail("replay needs the path of the reference stream"))
            replayPressure()
        }
        else -> fail("unknown test name; use coverage, replay, errors or page")
    }
}
