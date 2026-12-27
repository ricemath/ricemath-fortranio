import com.ricemath.fortranio.kotlin.Blanks
import com.ricemath.fortranio.kotlin.CompareOptions
import com.ricemath.fortranio.kotlin.Endian
import com.ricemath.fortranio.kotlin.ErrorKind
import com.ricemath.fortranio.kotlin.Format
import com.ricemath.fortranio.kotlin.Fortranio
import com.ricemath.fortranio.kotlin.FortranioException
import com.ricemath.fortranio.kotlin.Kind
import com.ricemath.fortranio.kotlin.RecordReader
import com.ricemath.fortranio.kotlin.RecordWriter
import com.ricemath.fortranio.kotlin.Value
import com.ricemath.fortranio.kotlin.Values
import java.io.ByteArrayOutputStream
import java.nio.file.Files
import java.nio.file.Path
import kotlin.system.exitProcess

private var sink: Any? = null
private var failures = 0
private val failed = ArrayList<String>()

private fun ok(cond: Boolean, what: String) {
    if (!cond) {
        failures++
        if (failed.size < 20) failed.add(what)
        System.err.println("FAIL: $what")
    }
}

private fun eq(got: Any?, want: Any?, what: String) = ok(got == want, "$what: got $got, want $want")

private fun root(): Path {
    var p: Path? = Path.of(System.getProperty("user.dir")).toAbsolutePath()
    while (p != null && !Files.exists(p.resolve("tests/data/VERSION"))) p = p.parent
    return p ?: throw IllegalStateException("run from inside the repository")
}

private fun bits8(hex: String) = java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(hex, 16))
private fun bits4(hex: String) = java.lang.Float.intBitsToFloat(Integer.parseUnsignedInt(hex, 16))

// ---- coverage ----

/** The text that must be in the wrapper source for a C function without the plain `J.name(` call. */
private val special = mapOf(
    "format_parse" to "J.Format.parse(", "format_free" to "class Format", "format_read" to "inner.read(",
    "format_write" to "inner.write(*values)", "records_new" to "J.RecordReader(", "records_free" to "class RecordReader",
    "records_next" to "inner.next()", "writer_new" to "J.RecordWriter(", "writer_free" to "class RecordWriter",
    "writer_write" to "inner.write(data)", "writer_bytes" to "inner.bytes()",
    "compare_arrays_f32" to "a: FloatArray",
)

private fun camel(name: String): String {
    val sb = StringBuilder()
    var up = false
    for (c in name) {
        if (c == '_') up = true else { sb.append(if (up) c.uppercaseChar() else c); up = false }
    }
    return sb.toString()
}

private fun coverage(args: List<String>) {
    val r = root()
    val header = Files.readString(if (args.isNotEmpty()) Path.of(args[0]) else r.resolve("capi/include/ricemath_fortranio.h"))
    val names = Regex("(?m)^[A-Za-z_][\\w\\s\\*]*?\\brm_fortranio_(\\w+)\\(").findAll(header).map { it.groupValues[1] }.toList()
    ok(names.isNotEmpty(), "no function found in the C headers")
    val src = Files.walk(r.resolve("kotlin/src/main/kotlin")).use { s ->
        s.filter { it.toString().endsWith(".kt") }.map { Files.readString(it) }.toList().joinToString("\n")
    }
    val reasons = Files.readAllLines(r.resolve("kotlin/not-in-this-package.tsv")).drop(1)
        .filter { it.isNotBlank() }.associate { it.substringBefore('\t') to it.substringAfter('\t', "") }
    for (n in names) {
        val token = special[n] ?: ("J." + camel(n) + "(")
        val found = src.contains(token)
        val reason = reasons[n] ?: reasons["rm_fortranio_$n"]
        ok(found || !reason.isNullOrBlank(), "rm_fortranio_$n has no Kotlin call and no line in kotlin/not-in-this-package.tsv")
        println("coverage: rm_fortranio_$n " + if (found) "wrapped" else "not in this package: $reason")
    }
    println("coverage: ${names.size} functions read from the headers")
}

// ---- replay ----

private lateinit var data: Path
private fun lines(name: String): List<String> = Files.readAllLines(data.resolve(name))
private fun blanks(code: String) = if (code == "Z") Blanks.ZERO else Blanks.NULL

private fun expectError(line: String, fn: () -> Unit) {
    try {
        fn()
        ok(false, "expected error: $line")
    } catch (e: FortranioException) {
        ok(e.kind() != null, line)
    }
}

private fun real(big: Boolean, last: String, line: String, fn: () -> Number) {
    if (last == "ERR") return expectError(line) { sink = fn() }
    val n = fn()
    when {
        last == "NAN" -> ok(n.toDouble().isNaN(), line)
        big -> eq(java.lang.Double.doubleToRawLongBits(n.toDouble()), java.lang.Long.parseUnsignedLong(last, 16), line)
        else -> eq(java.lang.Float.floatToRawIntBits(n.toFloat()), Integer.parseUnsignedInt(last, 16), line)
    }
}

private fun scalar(last: String, line: String, want: Any?, fn: () -> Any?) {
    if (last == "ERR") expectError(line) { sink = fn() } else eq(fn(), want, line)
}

private fun numread() {
    var n = 0
    var f64 = 0
    var f32 = 0
    for (line in lines("numread.out")) {
        if (line.isEmpty()) continue
        n++
        val p = line.split("|")
        val last = p.last()
        when (p[0]) {
            "FREE" -> { f64++; real(true, last, line) { Fortranio.parseRealFree(p[1]) } }
            "FREE4" -> { f32++; real(false, last, line) { Fortranio.parseRealFreeF32(p[1]) } }
            "FIELD" -> real(true, last, line) {
                Fortranio.parseRealField(p[5], width = p[3].toInt(), decimals = p[4].toInt(), scale = p[2].toInt(), blanks = blanks(p[1]))
            }
            "INT" -> scalar(last, line, last.toLongOrNull()) { Fortranio.parseIntField(p[3], p[2].toInt(), blanks(p[1])) }
            "RADIX" -> scalar(last, line, if (last == "ERR") null else java.lang.Long.parseUnsignedLong(last, 16)) {
                Fortranio.parseRadixField(p[3], radix = p[1].toInt(), width = p[2].toInt())
            }
            "LOGICAL" -> scalar(last, line, last == "T") { Fortranio.parseLogicalField(p[2], p[1].toInt()) }
            "FIXED" -> eq(Fortranio.digitsFixed(bits8(p[1]), p[2].toInt()), p[3].removeSuffix("."), line)
            "EXP" -> {
                val me = p[3].split("E")
                val got = Fortranio.digitsExp(bits8(p[1]), p[2].toInt())
                eq(got.digits, me[0].replace(".", ""), line)
                eq(got.exponent, me[1].toInt(), line)
            }
            else -> ok(false, "unexpected numread kind: $line")
        }
    }
    ok(n > 1000, "numread lines: $n")
    ok(f64 > 0 && f32 > 0, "numread has double ($f64) and float ($f32) lines")
}

private fun decode(item: String): Value {
    val tag = item.substringBefore(':')
    val x = item.substringAfter(':')
    return when (tag) {
        "I4" -> Values.int4(x.toInt())
        "I8" -> Values.int8(x.toLong())
        "R4" -> Values.real4(bits4(x))
        "R8" -> Values.real8(bits8(x))
        "L" -> Values.logical(x == "T")
        "A" -> Values.text(x)
        "C4" -> Values.complex4(bits4(x.substringBefore(':')), bits4(x.substringAfter(':')))
        "C8" -> Values.complex8(bits8(x.substringBefore(':')), bits8(x.substringAfter(':')))
        else -> throw IllegalArgumentException(tag)
    }
}

private fun spec(s: String): Array<Value> = if (s == "NONE") emptyArray() else s.split(";").map { decode(it) }.toTypedArray()

private fun fmtwrite() {
    val fmt = ArrayList<String>()
    val spc = ArrayList<String>()
    val want = ArrayList<MutableList<String>?>()
    for (line in lines("fmtwrite.out")) {
        if (line.isEmpty()) continue
        val p = line.split("|", limit = 4)
        val text = if (p.size > 3) p[3] else ""
        when (p[2]) {
            "ERR" -> { fmt.add(p[0]); spc.add(p[1]); want.add(null) }
            "1" -> { fmt.add(p[0]); spc.add(p[1]); want.add(mutableListOf(text)) }
            else -> want.last()!!.add(text)
        }
    }
    ok(fmt.size > 1000, "fmtwrite cases: ${fmt.size}")
    for (k in fmt.indices) {
        val what = fmt[k] + " | " + spc[k]
        val w = want[k]
        if (w == null) {
            try {
                Format.parse("(" + fmt[k] + ")").use { it.write(*spec(spc[k])) }
                ok(false, "expected error: $what")
            } catch (e: FortranioException) {
                ok(e.kind() != null, what)
            }
        } else {
            Format.parse("(" + fmt[k] + ")").use { eq(it.write(*spec(spc[k])), w.joinToString("\n") + "\n", what) }
        }
    }
}

private fun listout() {
    val specs = ArrayList<String>()
    val want = ArrayList<MutableList<String>>()
    for (line in lines("listout.out")) {
        if (line.startsWith("#")) { specs.add(line.substring(1)); want.add(mutableListOf()) } else want.last().add(line)
    }
    ok(specs.size > 100, "listout cases")
    for (k in specs.indices) eq(Fortranio.listWrite(*spec(specs[k])), want[k].joinToString("\n") + "\n", specs[k])
}

private fun unformatted() {
    val variants = listOf(Triple("m4le", 4, Endian.LITTLE), Triple("m8le", 8, Endian.LITTLE),
        Triple("m4be", 4, Endian.BIG), Triple("m8be", 8, Endian.BIG))
    for ((name, marker, endian) in variants) {
        val table = sortedMapOf<String, ByteArrayOutputStream>()
        for (line in lines("unfmt_$name.out")) {
            val p = line.trim().split(Regex("\\s+"))
            if (p.size < 2) continue
            val b = table.getOrPut(p[0] + " " + p[1]) { ByteArrayOutputStream() }
            if (p.size > 2) b.writeBytes(java.util.HexFormat.of().parseHex(p[2]))
        }
        val recs = ArrayList<ByteArray>()
        RecordReader(table["FILE SEQ"]!!.toByteArray(), marker, endian).use { r ->
            while (true) recs.add(r.next() ?: break)
        }
        eq(recs.size, 6, "$name record count")
        for (k in recs.indices) ok(recs[k].contentEquals(table["DATA S${k + 1}"]!!.toByteArray()), "$name record ${k + 1}")
        val again = RecordWriter(marker, endian).use { w -> recs.forEach { w.write(it) }; w.bytes() }
        RecordReader(again, marker, endian).use { r ->
            for (k in recs.indices) ok(r.next()!!.contentEquals(recs[k]), "$name rewrite $k")
            ok(r.next() == null, "$name rewrite end")
        }
    }
}

private fun compareAndCapture() {
    val text = Files.readString(data.resolve("compare.out"))
    ok(Fortranio.compareText(text, text, CompareOptions(nanEqual = true)).equal, "nan equal")
    ok(!Fortranio.compareText(text, text, CompareOptions(nanEqual = false)).equal, "nan unequal")
    val files = sortedMapOf<String, ByteArrayOutputStream>()
    var cur: ByteArrayOutputStream? = null
    for (ln in lines("capture.out")) {
        if (ln.startsWith("FILE ")) {
            cur = ByteArrayOutputStream()
            files[ln.split(Regex("\\s+"))[1]] = cur
        } else if (cur != null && ln.isNotBlank()) {
            cur.writeBytes(java.util.HexFormat.of().parseHex(ln.trim()))
        }
    }
    ok(files.containsKey("A") && files.containsKey("B"), "capture files")
    for ((k, v) in files) {
        val rep = Fortranio.replayReport(v.toByteArray(), absTol = 1e-12, relTol = 1e-12)
        ok(rep.equal, "capture $k: ${rep.text}")
    }
    val a = doubleArrayOf(1.0, 2.0, 3.0, 4.0)
    val b = doubleArrayOf(1.0, 2.0, 3.0, 4.0 + 1e-3)
    ok(!Fortranio.compareArrays(a, b, longArrayOf(2, 2)).equal, "arrays differ")
    ok(Fortranio.compareArrays(a, b, longArrayOf(2, 2), CompareOptions(absTol = 1e-2)).equal, "arrays within tolerance")
    val fa = floatArrayOf(1f, 2f)
    ok(Fortranio.compareArrays(fa, fa, longArrayOf(2)).equal, "f32 arrays")
    ok(!Fortranio.compareArrays(fa, floatArrayOf(1f, 2.5f), longArrayOf(2)).equal, "f32 arrays differ")
}

private fun listin() {
    val r = Fortranio.listRead("1 2 3", Values.expect(Kind.REAL8), Values.expect(Kind.REAL8), Values.expect(Kind.REAL8))
    eq(r.values[2].re(), 3.0, "list read")
    ok(!r.defaulted[0], "not defaulted")
    Format.parse("(F6.2/F5.0)").use { f ->
        val v = f.read("1234\n12+3", Values.expect(Kind.REAL8), Values.expect(Kind.REAL8))
        eq(v[0].re(), 12.34, "format read 1")
        eq(v[1].re(), 12000.0, "format read 2")
    }
    eq(Fortranio.trim("ab   "), "ab", "trim")
    eq(Fortranio.expandTabs("a\tb"), "a       b", "tabs")
    // Float field read: no recorded data, so a value of the Java tests of the field reader is used.
    eq(Fortranio.parseRealFieldF32("1234", width = 4, decimals = 2), 12.34f, "field f32")
}

private fun replay() {
    data = root().resolve("tests/data")
    numread(); fmtwrite(); listout(); unformatted(); compareAndCapture(); listin()
    println("replay: parseRealFieldF32 has no replay data in tests/data (numread.out has FIELD for double only); one fixed value is checked")
    println("replay: compareArrays(Float) has no recorded data; checked with a small case. readUnformatted has no C function: it reads no data here")
}

// ---- errors ----

private fun errors() {
    try {
        Fortranio.parseRealFree("abc")
        ok(false, "parseRealFree(abc) must throw")
    } catch (e: FortranioException) {
        eq(e.kind(), ErrorKind.INVALID_INPUT, "kind")
        eq(e.arg(), "text", "arg")
        ok(e.reason().isNotEmpty(), "reason")
        eq(e.position(), 0L, "position")
    }
    try {
        Fortranio.parseIntField("99999999999999999999", 20)
        ok(false, "overflow must throw")
    } catch (e: FortranioException) {
        eq(e.kind(), ErrorKind.OVERFLOW, "overflow kind")
    }
    try {
        RecordReader(byteArrayOf(1, 2, 3), marker = 5)
        ok(false, "bad marker must throw")
    } catch (e: FortranioException) {
        ok(e.kind() != ErrorKind.INTERNAL, "bad marker kind ${e.kind()}")
    }
    try {
        Format.parse("(I5")
        ok(false, "bad format must throw")
    } catch (e: FortranioException) {
        eq(e.kind(), ErrorKind.INVALID_INPUT, "format kind")
    }
    eq(Fortranio.parseRealFree("2.5"), 2.5, "the process goes on")
}

// ---- page ----

private fun page(args: List<String>) {
    val r = root()
    val text = Files.readString(if (args.isNotEmpty()) Path.of(args[0]) else r.resolve("kotlin/README.md"))
    ok(!text.contains("<!-- package: in preparation -->"), "the page says: in preparation")
    for (h in listOf("## Install", "## Example", "## Errors", "## Functions", "## Release notes")) ok(text.contains("\n$h"), "page has no $h")
    val header = Files.readString(r.resolve("capi/include/ricemath_fortranio.h"))
    val names = Regex("(?m)^[A-Za-z_][\\w\\s\\*]*?\\brm_fortranio_(\\w+)\\(").findAll(header).map { it.groupValues[1] }.toList()
    ok(names.isNotEmpty(), "no function found in the C headers")
    for (n in names) ok(text.contains("`rm_fortranio_$n`"), "the page has no line for rm_fortranio_$n")
    ok(Regex("```kotlin\n[\\s\\S]*?```\\s*\nOutput:\n\n```text\n").containsMatchIn(text), "the page has no example with output")
}

fun main(args: Array<String>) {
    val rest = args.drop(1)
    when (args.firstOrNull()) {
        "coverage" -> coverage(rest)
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page(rest)
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
    if (failures > 0) throw AssertionError("${args[0]}: $failures failure(s): " + failed.joinToString("; "))
    println("${args[0]}: ok")
    exitProcess(0)
}
