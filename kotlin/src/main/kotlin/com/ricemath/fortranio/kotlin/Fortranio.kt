package com.ricemath.fortranio.kotlin

import java.nio.file.Path
import com.ricemath.fortranio.CompareOptions as JCompareOptions
import com.ricemath.fortranio.Fortranio as J

/** How blanks inside a numeric field are read. */
typealias Blanks = com.ricemath.fortranio.Blanks

/** Byte order of the record markers of an unformatted file. */
typealias Endian = com.ricemath.fortranio.Endian

/** The Fortran type of a [Value]. */
typealias Kind = com.ricemath.fortranio.Kind

/** The reason class of an error: `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER`, `INTERNAL` or `LIBRARY`. */
typealias ErrorKind = com.ricemath.fortranio.ErrorKind

/** The error thrown when the library rejects an input. It has `kind()`, `arg()`, `position()` and `reason()`. */
typealias FortranioException = com.ricemath.fortranio.FortranioException

/** A tagged Fortran value. Make one with the functions of [Values]. */
typealias Value = com.ricemath.fortranio.Value

/**
 * Significant digits and the decimal exponent of a number.
 *
 * @property digits the digits
 * @property exponent the decimal exponent
 */
data class DigitsExp(val digits: String, val exponent: Int)

/**
 * The result of a list-directed read.
 *
 * @property values the values read
 * @property defaulted for each value, true when a null item left it unset
 */
class ListResult(val values: List<Value>, val defaulted: List<Boolean>)

/**
 * The result of a comparison.
 *
 * @property equal true when the inputs agree within the tolerances
 * @property text the report text
 */
data class CompareReport(val equal: Boolean, val text: String)

/**
 * Options of a comparison.
 *
 * @property absTol absolute tolerance
 * @property relTol relative tolerance
 * @property printedDigits digits printed in a report
 * @property nanEqual true when two NaN values are equal
 * @property exactBlanks true when blanks must match exactly
 */
data class CompareOptions(
    val absTol: Double = 0.0,
    val relTol: Double = 0.0,
    val printedDigits: Int = 0,
    val nanEqual: Boolean = false,
    val exactBlanks: Boolean = false,
) {
    internal fun toJava(): JCompareOptions = JCompareOptions(absTol, relTol, printedDigits, nanEqual, exactBlanks)
}

/** Makers of [Value] objects, for writing and for placeholders when reading. */
object Values {
    /** Makes a 4-byte integer from [v]. */
    fun int4(v: Int): Value = Value.int4(v)

    /** Makes an 8-byte integer from [v]. */
    fun int8(v: Long): Value = Value.int8(v)

    /** Makes a single real from [v]. */
    fun real4(v: Float): Value = Value.real4(v)

    /** Makes a double real from [v]. */
    fun real8(v: Double): Value = Value.real8(v)

    /** Makes a single complex from [re] and [im]. */
    fun complex4(re: Float, im: Float): Value = Value.complex4(re, im)

    /** Makes a double complex from [re] and [im]. */
    fun complex8(re: Double, im: Double): Value = Value.complex8(re, im)

    /** Makes a logical from [v]. */
    fun logical(v: Boolean): Value = Value.logical(v)

    /** Makes a character value from [v]. */
    fun text(v: String): Value = Value.text(v)

    /** Makes a placeholder of type [kind], to read a value of that type. */
    fun expect(kind: Kind): Value = Value.expect(kind)

    /** Makes a placeholder for a character value of [width] characters. */
    fun expectText(width: Int): Value = Value.expectText(width)
}

/** A parsed `FORMAT`. Close it when done; use `use { }`. */
class Format private constructor(private val inner: J.Format) : AutoCloseable {
    /** Reads values from [records] (lines joined by newlines). Give one placeholder in [expected] for each value. */
    fun read(records: String, vararg expected: Value): List<Value> = inner.read(records, *expected).toList()

    /** Writes [values] and returns the records, each ended by a newline. */
    fun write(vararg values: Value): String = inner.write(*values)

    /** Frees the parsed `FORMAT`. */
    override fun close() = inner.close()

    companion object {
        /** Parses a `FORMAT` such as `(I5,F8.3)`. */
        fun parse(text: String): Format = Format(J.Format.parse(text))
    }
}

/** A reader of the records of an unformatted sequential file held in memory. */
class RecordReader(data: ByteArray, marker: Int = 4, endian: Endian = Endian.LITTLE) : AutoCloseable {
    private val inner = J.RecordReader(data, marker, endian)

    /** Returns the next record, or `null` at the end. */
    fun next(): ByteArray? = inner.next()

    /** Frees the reader. */
    override fun close() = inner.close()
}

/** A writer of unformatted sequential records into memory. */
class RecordWriter(marker: Int = 4, endian: Endian = Endian.LITTLE) : AutoCloseable {
    private val inner = J.RecordWriter(marker, endian)

    /** Appends one record. */
    fun write(data: ByteArray) = inner.write(data)

    /** Returns the bytes written so far. */
    fun bytes(): ByteArray = inner.bytes()

    /** Frees the writer. */
    override fun close() = inner.close()
}

/** The functions of the library. Each one calls the Java package, which calls the C library. */
object Fortranio {
    /** Reads a real in list-directed form (`1.5D-3`, `1.5+3`, `inf`) from [text]. */
    fun parseRealFree(text: String): Double = J.parseRealFree(text)

    /** Reads [text] as [parseRealFree] does, rounded once to `Float`. */
    fun parseRealFreeF32(text: String): Float = J.parseRealFreeF32(text)

    /** Reads an `Fw.d` field: [width] is `w`, [decimals] is `d`, [scale] is the `P` factor. */
    fun parseRealField(
        text: String,
        width: Int = text.length,
        decimals: Int = 0,
        scale: Int = 0,
        blanks: Blanks = Blanks.NULL,
    ): Double = J.parseRealField(text, width, decimals, scale, blanks)

    /** Reads an `Fw.d` field as [parseRealField] does, and returns a `Float`. */
    fun parseRealFieldF32(
        text: String,
        width: Int = text.length,
        decimals: Int = 0,
        scale: Int = 0,
        blanks: Blanks = Blanks.NULL,
    ): Float = J.parseRealFieldF32(text, width, decimals, scale, blanks)

    /** Reads an `Iw` field of [width] characters. */
    fun parseIntField(text: String, width: Int = text.length, blanks: Blanks = Blanks.NULL): Long =
        J.parseIntField(text, width, blanks)

    /** Reads a `Bw`, `Ow` or `Zw` field ([radix] 2, 8 or 16). The result is an unsigned 64-bit number in a `Long`. */
    fun parseRadixField(text: String, radix: Int, width: Int = text.length, blanks: Blanks = Blanks.NULL): Long =
        J.parseRadixField(text, width, radix, blanks)

    /** Reads an `Lw` field of [width] characters. */
    fun parseLogicalField(text: String, width: Int = text.length): Boolean = J.parseLogicalField(text, width)

    /** Gives the exact digits of [x] with [places] places after the point, ties to even. */
    fun digitsFixed(x: Double, places: Int): String = J.digitsFixed(x, places)

    /** Gives [digits] significant digits of [x] and the decimal exponent. */
    fun digitsExp(x: Double, digits: Int): DigitsExp = J.digitsExp(x, digits).let { DigitsExp(it.digits(), it.exponent()) }

    /** Replaces the tabs in [text] by blanks to the next multiple of 8 columns. */
    fun expandTabs(text: String): String = J.expandTabs(text)

    /** Removes the blanks at the end of [text], as Fortran `TRIM`. */
    fun trim(text: String): String = J.trim(text)

    /** Reads list-directed [text]. Give one placeholder in [expected] for each value. */
    fun listRead(text: String, vararg expected: Value, decimalComma: Boolean = false): ListResult =
        J.listRead(text, decimalComma, *expected).let { ListResult(it.values().toList(), it.defaulted().toList()) }

    /** Writes [values] list-directed as gfortran does. [lineLength] 0 means the default. */
    fun listWrite(vararg values: Value, lineLength: Int = 0): String = J.listWrite(lineLength, *values)

    /** Reads all the records of the unformatted [file]. */
    fun readUnformatted(file: Path, marker: Int = 4, endian: Endian = Endian.LITTLE): List<ByteArray> =
        J.readUnformatted(file, marker, endian)

    /** Compares two texts by their numbers. With the default [options] the numbers must be equal. */
    fun compareText(a: String, b: String, options: CompareOptions? = null): CompareReport =
        J.compareText(a, b, options?.toJava()).let { CompareReport(it.equal(), it.text()) }

    /** Compares two column-major arrays of [shape]. */
    fun compareArrays(a: DoubleArray, b: DoubleArray, shape: LongArray, options: CompareOptions? = null): CompareReport =
        J.compareArrays(a, b, shape, options?.toJava()).let { CompareReport(it.equal(), it.text()) }

    /** Compares two column-major `Float` arrays of [shape]. */
    fun compareArrays(a: FloatArray, b: FloatArray, shape: LongArray, options: CompareOptions? = null): CompareReport =
        J.compareArrays(a, b, shape, options?.toJava()).let { CompareReport(it.equal(), it.text()) }

    /** Replays recorded calls in [cases] against their own recorded outputs. */
    fun replayReport(cases: ByteArray, absTol: Double = 0.0, relTol: Double = 0.0): CompareReport =
        J.replayReport(cases, absTol, relTol).let { CompareReport(it.equal(), it.text()) }
}
