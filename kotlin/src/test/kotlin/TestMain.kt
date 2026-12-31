import com.ricemath.fluidnetwork.ErrorKind
import com.ricemath.fluidnetwork.FluidNetworkException
import com.ricemath.fluidnetwork.Measured
import com.ricemath.fluidnetwork.kotlin.bulkDecay
import com.ricemath.fluidnetwork.kotlin.colebrookFrictionFactor
import com.ricemath.fluidnetwork.kotlin.darcyFrictionFactor
import com.ricemath.fluidnetwork.kotlin.darcyWeisbachLoss
import com.ricemath.fluidnetwork.kotlin.emitterFlow
import com.ricemath.fluidnetwork.kotlin.hazenWilliamsLoss
import com.ricemath.fluidnetwork.kotlin.hazenWilliamsResistance
import com.ricemath.fluidnetwork.kotlin.churchillFrictionFactor
import com.ricemath.fluidnetwork.kotlin.haalandFrictionFactor
import com.ricemath.fluidnetwork.kotlin.manningLoss
import com.ricemath.fluidnetwork.kotlin.minorLoss
import com.ricemath.fluidnetwork.kotlin.pressureDemand
import com.ricemath.fluidnetwork.kotlin.reynolds
import com.ricemath.fluidnetwork.kotlin.workLen
import java.io.File

private const val WRAPPERS = "kotlin/src/main/kotlin/com/ricemath/fluidnetwork/kotlin/Functions.kt"
private const val PAGE = "kotlin/README.md"
private const val REASONS = "kotlin/not-in-this-package.tsv"
private val HEADERS = listOf(
    "capi/include/ricemath_fluidnetwork.h",
    "capi/include/ricemath_fluid_network_uncertain.h",
    "capi/include/ricemath_fluidnetwork_forms.h",
)
private val NAME = Regex("""\b(rm_fluid_?network_([a-z0-9_]+))\(""")
private val REAL_INPUT = Regex("""const\s+float\s*[*(]|\bfloat\s+[a-z_0-9]+\s*[,)]""")

private fun camel(name: String): String {
    val out = StringBuilder()
    var up = false
    for (ch in name) {
        if (ch == '_') {
            up = true
        } else {
            out.append(if (up) ch.uppercaseChar() else ch)
            up = false
        }
    }
    return out.toString()
}

/** Tells whether the wrapper source has a call for the C function of one header line. */
private fun covered(full: String, rest: String, line: String, wrapper: List<String>): Boolean {
    val measured = full.startsWith("rm_fluid_network_")
    var base = rest
    if (measured) {
        if (!base.endsWith("_u")) return false
        base = base.removeSuffix("_u")
    }
    val single = base.endsWith("_f32")
    if (single) base = base.removeSuffix("_f32")
    if (measured && single) return false
    val lines = wrapper.filter { it.startsWith("fun ") }
    fun has(name: String, part: String?): Boolean =
        lines.any { it.startsWith("fun $name(") && (part == null || it.contains(part)) }
    return when {
        measured -> has(camel(base), ": Measured")
        single && REAL_INPUT.containsMatchIn(line) ->
            has(camel(base), ": Float") || has(camel(base), "FloatArray")
        single -> has(camel(base) + "F32", null)
        else -> has(camel(base), null)
    }
}

private fun reasonNames(): Set<String> =
    File(REASONS).readLines().filter { it.contains('\t') }.map { it.substringBefore('\t') }.toSet()

/** Gives the C functions of the header lines with no wrapper call and no reason line. */
private fun missing(headerLines: List<String>, wrapper: List<String>, reasons: Set<String>): List<String> {
    val out = mutableListOf<String>()
    for (line in headerLines) {
        val m = NAME.find(line)
        if (m == null || line.startsWith("#")) continue
        val full = m.groupValues[1]
        if (full in reasons) continue
        if (!covered(full, m.groupValues[2], line, wrapper)) out.add(full)
    }
    return out
}

private fun coverage() {
    // Read the headers again at each run: other tasks add functions.
    val lines = HEADERS.flatMap { File(it).readLines() }
    val seen = lines.count { !it.startsWith("#") && NAME.containsMatchIn(it) }
    check(seen > 0) { "the header scan found no function" }
    val wrapper = File(WRAPPERS).readLines()
    val reasons = reasonNames()
    val names = lines.mapNotNull { NAME.find(it)?.groupValues?.get(1) }.toSet()
    val stale = reasons.filter { it !in names }
    check(stale.isEmpty()) { "$REASONS names functions that no header has: $stale" }
    val gone = missing(lines, wrapper, reasons)
    check(gone.isEmpty()) { "no Kotlin call and no line in $REASONS for: $gone" }
    // A function with no call and no reason line must fail the check and be named.
    val probe = missing(listOf("int32_t rm_fluidnetwork_no_such_function(double x);"), wrapper, reasons)
    check(probe == listOf("rm_fluidnetwork_no_such_function")) { "the check does not name a missing function" }
    println("coverage ok: $seen header functions checked")
}

private fun numbers(text: String): DoubleArray = text.split(",").map { it.toDouble() }.toDoubleArray()

private fun doubleTable(): Map<String, (DoubleArray) -> Double> = mapOf(
    "reynolds" to { a -> reynolds(a[0], a[1], a[2]) },
    "darcy_friction_factor" to { a -> darcyFrictionFactor(a[0], a[1]) },
    "churchill_friction_factor" to { a -> churchillFrictionFactor(a[0], a[1]) },
    "haaland_friction_factor" to { a -> haalandFrictionFactor(a[0], a[1]) },
    "hazen_williams_resistance" to { a -> hazenWilliamsResistance(a[0], a[1], a[2]) },
    "hazen_williams_loss" to { a -> hazenWilliamsLoss(a[1], a[2], a[3], a[4])[a[0].toInt()] },
    "darcy_weisbach_loss" to { a -> darcyWeisbachLoss(a[1], a[2], a[3], a[4], a[5])[a[0].toInt()] },
    "colebrook_friction_factor" to { a -> colebrookFrictionFactor(a[1], a[2])[a[0].toInt()] },
    "manning_loss" to { a -> manningLoss(a[1], a[2], a[3], a[4])[a[0].toInt()] },
    "minor_loss" to { a -> minorLoss(a[1], a[2], a[3])[a[0].toInt()] },
    "emitter_flow" to { a -> emitterFlow(a[1], a[2], a[3])[a[0].toInt()] },
    "pressure_demand" to { a -> pressureDemand(a[1], a[2], a[3], a[4], a[5])[a[0].toInt()] },
)

private fun floatTable(): Map<String, (DoubleArray) -> Double> {
    fun f(a: DoubleArray, i: Int): Float = a[i].toFloat()
    return mapOf(
        "reynolds" to { a -> reynolds(f(a, 0), f(a, 1), f(a, 2)).toDouble() },
        "darcy_friction_factor" to { a -> darcyFrictionFactor(f(a, 0), f(a, 1)).toDouble() },
        "churchill_friction_factor" to { a -> churchillFrictionFactor(f(a, 0), f(a, 1)).toDouble() },
        "haaland_friction_factor" to { a -> haalandFrictionFactor(f(a, 0), f(a, 1)).toDouble() },
        "hazen_williams_resistance" to { a -> hazenWilliamsResistance(f(a, 0), f(a, 1), f(a, 2)).toDouble() },
        "hazen_williams_loss" to { a ->
            hazenWilliamsLoss(f(a, 1), f(a, 2), f(a, 3), f(a, 4))[a[0].toInt()].toDouble()
        },
        "darcy_weisbach_loss" to { a ->
            darcyWeisbachLoss(f(a, 1), f(a, 2), f(a, 3), f(a, 4), f(a, 5))[a[0].toInt()].toDouble()
        },
        "colebrook_friction_factor" to { a ->
            colebrookFrictionFactor(f(a, 1), f(a, 2))[a[0].toInt()].toDouble()
        },
        "manning_loss" to { a -> manningLoss(f(a, 1), f(a, 2), f(a, 3), f(a, 4))[a[0].toInt()].toDouble() },
        "minor_loss" to { a -> minorLoss(f(a, 1), f(a, 2), f(a, 3))[a[0].toInt()].toDouble() },
        "emitter_flow" to { a -> emitterFlow(f(a, 1), f(a, 2), f(a, 3))[a[0].toInt()].toDouble() },
        "pressure_demand" to { a ->
            pressureDemand(f(a, 1), f(a, 2), f(a, 3), f(a, 4), f(a, 5))[a[0].toInt()].toDouble()
        },
    )
}

/** Replays one data file; gives the function names that it replayed. */
private fun replayFile(path: String, table: Map<String, (DoubleArray) -> Double>, eps: Double, tiny: Double): Set<String> {
    val seen = mutableSetOf<String>()
    var checked = 0
    for (line in File(path).readLines()) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        val f = line.split("\t")
        if (f.size < 6 || f[2] != "-") continue
        val run = table[f[0]] ?: continue
        val got = run(numbers(f[1]))
        val expected = f[3].toDouble()
        val bound = f[5].toDouble() * (eps * f[4].toDouble() + tiny)
        if (!(Math.abs(got - expected) <= bound)) {
            throw AssertionError("${f[0]} ${f[1]}: got $got, data $expected")
        }
        seen.add(f[0])
        checked++
    }
    check(checked >= 100) { "only $checked rows of $path were replayed" }
    println("replay ok: $checked rows of $path")
    return seen
}

private fun replay() {
    val both = replayFile("tests/fixtures/values.tsv", doubleTable(), Math.ulp(1.0), java.lang.Double.MIN_NORMAL)
    val single = replayFile(
        "tests/fixtures/values_f32.tsv", floatTable(), Math.ulp(1.0f).toDouble(), java.lang.Float.MIN_NORMAL.toDouble(),
    )
    val all = File(WRAPPERS).readLines().filter { it.startsWith("fun ") && !it.contains(": Measured") }
        .map { it.removePrefix("fun ").substringBefore('(') }.toSortedSet()
    val snake = both + single
    val replayed = snake.map { s -> camel(s) }.toSet()
    for (name in all) {
        if (name !in replayed) {
            println("no replay data: $name (no row in the repository test data, or it takes arrays, records or text)")
        }
    }
}

private fun expectKind(kind: ErrorKind, call: () -> Unit) {
    try {
        call()
    } catch (error: FluidNetworkException) {
        check(error.kind() == kind) { "expected $kind, got ${error.kind()}" }
        return
    }
    throw AssertionError("no error, expected $kind")
}

private fun errors() {
    expectKind(ErrorKind.INVALID_INPUT) { workLen(junctions = Long.MAX_VALUE, pipes = Long.MAX_VALUE) }
    expectKind(ErrorKind.INVALID_STD_DEV) { Measured(1.0, -1.0) }
    val result = reynolds(Measured(0.1, 0.002), Measured(0.2, 0.001), Measured.exact(1e-6))
    check(result.isAvailable && result.stdDev() > 0.0) { "measured result lost its standard deviation" }
    check(result.value() == reynolds(q = 0.1, diameter = 0.2, viscosity = 1e-6)) { "nominal value differs" }
    val decay = bulkDecay(c0 = Measured(1.0, 0.1), k = Measured(0.1, 0.01), time = Measured(10.0, 0.0))
    check(decay.stdDev() > 0.0) { "bulkDecay lost its standard deviation" }
    println("errors ok")
}

private fun page() {
    val text = File(PAGE).readText()
    check(!text.contains("<!-- package: in preparation -->")) { "the page says the package is in preparation" }
    for (part in listOf("## Install", "## Quick start", "## Errors", "## Release notes", "functions:begin", "functions:end")) {
        check(text.contains(part)) { "the page lacks $part" }
    }
    val names = File(WRAPPERS).readLines().filter { it.startsWith("fun ") }
        .map { it.removePrefix("fun ").substringBefore('(').removeSuffix("Propagate").removeSuffix("F32") }.toSet()
    val absent = names.filter { !text.contains("| `$it` |") }
    check(absent.isEmpty()) { "the function table of the page has no line for: $absent" }
    val unlisted = reasonNames().filter { !text.contains("`$it`") }
    check(unlisted.isEmpty()) { "the page does not name the C functions of $REASONS: $unlisted" }
    println("page ok: ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.singleOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("give one test name: coverage, replay, errors or page")
    }
}
