package com.ricemath.fortranio;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.io.IOException;

/**
 * Reads and writes the numbers and text of Fortran programs. Every method calls the C library with its own
 * confined arena and keeps no memory after it returns. The methods are safe to call from several threads.
 */
public final class Fortranio {
    private Fortranio() {
    }

    // ---- numbers -------------------------------------------------------------------------------

    /**
     * Reads a real number in list-directed form.
     *
     * @param text the text, for example "1.5D-3"
     * @return the value
     */
    public static double parseRealFree(String text) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment out = a.allocate(8);
            Native.callChecked("rm_fortranio_parse_real_free", a.allocate(Native.DETAIL_SIZE), Native.bytes(a, b),
                (long) b.length, out);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Reads a real number in list-directed form, rounded once to single precision.
     *
     * @param text the text
     * @return the value
     */
    public static float parseRealFreeF32(String text) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment out = a.allocate(8);
            Native.callChecked("rm_fortranio_parse_real_free_f32", a.allocate(Native.DETAIL_SIZE),
                Native.bytes(a, b), (long) b.length, out);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /**
     * Reads an {@code Fw.d} field.
     *
     * @param text the field text
     * @param w the field width
     * @param d the digits after the point
     * @param scale the P scale factor
     * @param blanks how blanks are read
     * @return the value
     */
    public static double parseRealField(String text, int w, int d, int scale, Blanks blanks) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment out = a.allocate(8);
            Native.callChecked("rm_fortranio_parse_real_field", a.allocate(Native.DETAIL_SIZE), Native.bytes(a, b),
                (long) b.length, (long) w, (long) d, scale, blanks.ordinal(), out);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Reads an {@code Fw.d} field, rounded once to single precision.
     *
     * @param text the field text
     * @param w the field width
     * @param d the digits after the point
     * @param scale the P scale factor
     * @param blanks how blanks are read
     * @return the value
     */
    public static float parseRealFieldF32(String text, int w, int d, int scale, Blanks blanks) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment out = a.allocate(8);
            Native.callChecked("rm_fortranio_parse_real_field_f32", a.allocate(Native.DETAIL_SIZE),
                Native.bytes(a, b), (long) b.length, (long) w, (long) d, scale, blanks.ordinal(), out);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /**
     * Reads an {@code Iw} field.
     *
     * @param text the field text
     * @param w the field width
     * @param blanks how blanks are read
     * @return the value
     */
    public static long parseIntField(String text, int w, Blanks blanks) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment out = a.allocate(8);
            Native.callChecked("rm_fortranio_parse_int_field", a.allocate(Native.DETAIL_SIZE), Native.bytes(a, b),
                (long) b.length, (long) w, blanks.ordinal(), out);
            return out.get(JAVA_LONG, 0);
        }
    }

    /**
     * Reads a {@code Bw}, {@code Ow} or {@code Zw} field. The result is an unsigned 64-bit number held in a
     * {@code long}; use {@link Long#toUnsignedString(long)} to print it.
     *
     * @param text the field text
     * @param w the field width
     * @param radix 2, 8 or 16
     * @param blanks how blanks are read
     * @return the value
     */
    public static long parseRadixField(String text, int w, int radix, Blanks blanks) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment out = a.allocate(8);
            Native.callChecked("rm_fortranio_parse_radix_field", a.allocate(Native.DETAIL_SIZE),
                Native.bytes(a, b), (long) b.length, (long) w, radix, blanks.ordinal(), out);
            return out.get(JAVA_LONG, 0);
        }
    }

    /**
     * Reads an {@code Lw} field.
     *
     * @param text the field text
     * @param w the field width
     * @return the logical value
     */
    public static boolean parseLogicalField(String text, int w) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment out = a.allocate(8);
            Native.callChecked("rm_fortranio_parse_logical_field", a.allocate(Native.DETAIL_SIZE),
                Native.bytes(a, b), (long) b.length, (long) w, out);
            return out.get(JAVA_INT, 0) != 0;
        }
    }

    /**
     * Gives the exact digits of a number with a fixed count of places after the point.
     *
     * @param x the number
     * @param d the places after the point
     * @return the digits
     */
    public static String digitsFixed(double x, int d) {
        try (Arena a = Arena.ofConfined()) {
            return Native.outText(a, (out, cap, needed, detail) -> Native.call("rm_fortranio_digits_fixed", x,
                (long) d, out, cap, needed, detail));
        }
    }

    /**
     * Gives {@code n} significant digits of a number and the decimal exponent.
     *
     * @param x the number
     * @param n the count of significant digits
     * @return the digits and the exponent
     */
    public static DigitsExp digitsExp(double x, int n) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment exp = a.allocate(8);
            String digits = Native.outText(a, (out, cap, needed, detail) -> Native.call("rm_fortranio_digits_exp", x,
                (long) n, out, cap, needed, exp, detail));
            return new DigitsExp(digits, exp.get(JAVA_INT, 0));
        }
    }

    /**
     * Replaces tabs by blanks up to the next multiple of 8 columns.
     *
     * @param text the text
     * @return the text without tabs
     */
    public static String expandTabs(String text) {
        return textFn("rm_fortranio_expand_tabs", text);
    }

    /**
     * Removes the blanks at the end of a text, as Fortran {@code TRIM} does.
     *
     * @param text the text
     * @return the trimmed text
     */
    public static String trim(String text) {
        return textFn("rm_fortranio_trim", text);
    }

    private static String textFn(String fn, String text) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment in = Native.bytes(a, b);
            return Native.outText(a, (out, cap, needed, detail) -> Native.call(fn, in, (long) b.length, out, cap,
                needed, detail));
        }
    }

    // ---- values --------------------------------------------------------------------------------

    private static MemorySegment valuesIn(Arena a, Value[] values, boolean forRead) {
        MemorySegment seg = a.allocate(Math.max(1, values.length) * Native.VALUE_SIZE, 8);
        for (int k = 0; k < values.length; k++) {
            Value v = values[k];
            long o = k * Native.VALUE_SIZE;
            seg.set(JAVA_INT, o, v.kind().ordinal());
            seg.set(JAVA_LONG, o + 8, v.i());
            seg.set(JAVA_DOUBLE, o + 16, v.re());
            seg.set(JAVA_DOUBLE, o + 24, v.im());
            if (v.kind() == Kind.TEXT) {
                if (forRead) {
                    int w = v.width();
                    seg.set(ADDRESS, o + 32, a.allocate(w + 1L));
                    seg.set(JAVA_LONG, o + 40, (long) w);
                } else {
                    byte[] b = Native.utf8(v.text() == null ? "" : v.text());
                    seg.set(ADDRESS, o + 32, Native.bytes(a, b));
                    seg.set(JAVA_LONG, o + 40, (long) b.length);
                }
            }
        }
        return seg;
    }

    @SuppressWarnings("restricted")
    private static Value[] valuesOut(MemorySegment seg, Value[] expected) {
        Value[] r = new Value[expected.length];
        for (int k = 0; k < r.length; k++) {
            long o = k * Native.VALUE_SIZE;
            Kind kind = expected[k].kind();
            long i = seg.get(JAVA_LONG, o + 8);
            double re = seg.get(JAVA_DOUBLE, o + 16);
            double im = seg.get(JAVA_DOUBLE, o + 24);
            String text = null;
            if (kind == Kind.TEXT) {
                MemorySegment p = seg.get(ADDRESS, o + 32).reinterpret(expected[k].width() + 1L);
                text = new String(p.asSlice(0, expected[k].width()).toArray(JAVA_BYTE), StandardCharsets.UTF_8);
            }
            r[k] = new Value(kind, i, re, im, text, expected[k].width());
        }
        return r;
    }

    // ---- FORMAT --------------------------------------------------------------------------------

    /** A parsed FORMAT text. Close it to free the C object. */
    public static final class Format implements AutoCloseable {
        private MemorySegment handle;

        private Format(MemorySegment handle) {
            this.handle = handle;
        }

        /**
         * Parses a FORMAT text.
         *
         * @param text the text, for example "(I5,F8.3)"
         * @return the parsed format
         */
        public static Format parse(String text) {
            try (Arena a = Arena.ofConfined()) {
                byte[] b = Native.utf8(text);
                MemorySegment cell = a.allocate(8);
                Native.callChecked("rm_fortranio_format_parse", a.allocate(Native.DETAIL_SIZE), Native.bytes(a, b),
                    (long) b.length, cell);
                return new Format(Native.handle(cell));
            }
        }

        private MemorySegment live() {
            if (handle == null) {
                throw new IllegalStateException("format is closed");
            }
            return handle;
        }

        /**
         * Reads values from input records.
         *
         * @param records the records, joined by newlines
         * @param expected one placeholder for each value, see {@link Value#expect(Kind)}
         * @return the values read
         */
        public Value[] read(String records, Value... expected) {
            try (Arena a = Arena.ofConfined()) {
                byte[] b = Native.utf8(records);
                MemorySegment vals = valuesIn(a, expected, true);
                Native.callChecked("rm_fortranio_format_read", a.allocate(Native.DETAIL_SIZE), live(),
                    Native.bytes(a, b), (long) b.length, vals, (long) expected.length);
                return valuesOut(vals, expected);
            }
        }

        /**
         * Writes values.
         *
         * @param values the values
         * @return the records, each ended by a newline
         */
        public String write(Value... values) {
            try (Arena a = Arena.ofConfined()) {
                MemorySegment vals = valuesIn(a, values, false);
                return Native.outText(a, (out, cap, needed, detail) -> Native.call("rm_fortranio_format_write",
                    live(), vals, (long) values.length, out, cap, needed, detail));
            }
        }

        @Override
        public void close() {
            if (handle != null) {
                Native.call("rm_fortranio_format_free", handle);
                handle = null;
            }
        }
    }

    // ---- list-directed -------------------------------------------------------------------------

    /**
     * Reads values from list-directed text.
     *
     * @param text the text
     * @param decimalComma true when the decimal mark is a comma
     * @param expected one placeholder for each value
     * @return the values and a flag for each value left unset by a null item
     */
    public static ListResult listRead(String text, boolean decimalComma, Value... expected) {
        try (Arena a = Arena.ofConfined()) {
            byte[] b = Native.utf8(text);
            MemorySegment vals = valuesIn(a, expected, true);
            MemorySegment def = a.allocate(Math.max(1, expected.length));
            Native.callChecked("rm_fortranio_list_read", a.allocate(Native.DETAIL_SIZE), Native.bytes(a, b),
                (long) b.length, decimalComma ? 1 : 0, vals, (long) expected.length, def);
            boolean[] d = new boolean[expected.length];
            for (int k = 0; k < d.length; k++) {
                d[k] = def.get(JAVA_BYTE, k) != 0;
            }
            return new ListResult(valuesOut(vals, expected), d);
        }
    }

    /**
     * Writes values in list-directed form.
     *
     * @param lineLength the line length, 0 for the default
     * @param values the values
     * @return the text, each record ended by a newline
     */
    public static String listWrite(int lineLength, Value... values) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment vals = valuesIn(a, values, false);
            return Native.outText(a, (out, cap, needed, detail) -> Native.call("rm_fortranio_list_write", vals,
                (long) values.length, (long) lineLength, out, cap, needed, detail));
        }
    }

    // ---- unformatted records -------------------------------------------------------------------

    /** A reader of the records of an unformatted sequential file held in memory. Close it to free it. */
    public static final class RecordReader implements AutoCloseable {
        private MemorySegment handle;

        /**
         * Opens a reader on a copy of the data.
         *
         * @param data the file bytes
         * @param marker the size of a record marker, 4 or 8
         * @param endian the byte order of the markers
         */
        public RecordReader(byte[] data, int marker, Endian endian) {
            try (Arena a = Arena.ofConfined()) {
                MemorySegment cell = a.allocate(8);
                Native.callChecked("rm_fortranio_records_new", a.allocate(Native.DETAIL_SIZE), Native.bytes(a, data),
                    (long) data.length, marker, endian.ordinal(), cell);
                handle = Native.handle(cell);
            }
        }

        /**
         * Reads the next record.
         *
         * @return the record, or null at the end of the data
         */
        public byte[] next() {
            if (handle == null) {
                throw new IllegalStateException("reader is closed");
            }
            try (Arena a = Arena.ofConfined()) {
                MemorySegment has = a.allocate(8);
                long cap = 1024;
                for (int attempt = 0;; attempt++) {
                    MemorySegment out = a.allocate(cap);
                    MemorySegment needed = a.allocate(8);
                    MemorySegment detail = a.allocate(Native.DETAIL_SIZE);
                    int st = Native.call("rm_fortranio_records_next", handle, out, cap, needed, has, detail);
                    long need = needed.get(JAVA_LONG, 0);
                    if (st == 2 && attempt == 0 && need > cap) {
                        cap = need;
                        continue;
                    }
                    Native.check(st, detail);
                    if (has.get(JAVA_INT, 0) == 0) {
                        return null;
                    }
                    return out.asSlice(0, need).toArray(JAVA_BYTE);
                }
            }
        }

        @Override
        public void close() {
            if (handle != null) {
                Native.call("rm_fortranio_records_free", handle);
                handle = null;
            }
        }
    }

    /** A writer of unformatted sequential records into memory. Close it to free it. */
    public static final class RecordWriter implements AutoCloseable {
        private MemorySegment handle;

        /**
         * Opens a writer.
         *
         * @param marker the size of a record marker, 4 or 8
         * @param endian the byte order of the markers
         */
        public RecordWriter(int marker, Endian endian) {
            try (Arena a = Arena.ofConfined()) {
                MemorySegment cell = a.allocate(8);
                Native.callChecked("rm_fortranio_writer_new", a.allocate(Native.DETAIL_SIZE), marker, endian.ordinal(),
                    cell);
                handle = Native.handle(cell);
            }
        }

        private MemorySegment live() {
            if (handle == null) {
                throw new IllegalStateException("writer is closed");
            }
            return handle;
        }

        /**
         * Appends one record.
         *
         * @param data the record bytes
         */
        public void write(byte[] data) {
            try (Arena a = Arena.ofConfined()) {
                Native.callChecked("rm_fortranio_writer_write", a.allocate(Native.DETAIL_SIZE), live(),
                    Native.bytes(a, data), (long) data.length);
            }
        }

        /**
         * Copies the bytes written so far.
         *
         * @return the bytes
         */
        public byte[] bytes() {
            try (Arena a = Arena.ofConfined()) {
                return Native.outBytes(a, (out, cap, needed, detail) -> Native.call("rm_fortranio_writer_bytes",
                    live(), out, cap, needed, detail));
            }
        }

        @Override
        public void close() {
            if (handle != null) {
                Native.call("rm_fortranio_writer_free", handle);
                handle = null;
            }
        }
    }

    /**
     * Reads all the records of an unformatted file.
     *
     * @param file the file
     * @param marker the size of a record marker, 4 or 8
     * @param endian the byte order of the markers
     * @return the records
     * @throws IOException when the file cannot be read
     */
    public static java.util.List<byte[]> readUnformatted(Path file, int marker, Endian endian) throws IOException {
        java.util.List<byte[]> r = new java.util.ArrayList<>();
        try (RecordReader reader = new RecordReader(Files.readAllBytes(file), marker, endian)) {
            for (byte[] rec = reader.next(); rec != null; rec = reader.next()) {
                r.add(rec);
            }
        }
        return r;
    }

    // ---- compare and replay --------------------------------------------------------------------

    private static MemorySegment options(Arena a, CompareOptions o) {
        if (o == null) {
            return MemorySegment.NULL;
        }
        MemorySegment s = a.allocate(Native.OPTIONS_SIZE, 8);
        s.set(JAVA_DOUBLE, 0, o.absTol());
        s.set(JAVA_DOUBLE, 8, o.relTol());
        s.set(JAVA_INT, 16, o.printedDigits());
        s.set(JAVA_INT, 20, o.nanEqual() ? 1 : 0);
        s.set(JAVA_INT, 24, o.exactBlanks() ? 1 : 0);
        return s;
    }

    /**
     * Compares two texts by their numbers.
     *
     * @param a the first text
     * @param b the second text
     * @param opts the options, or null for exact numbers
     * @return the report
     */
    public static CompareReport compareText(String a, String b, CompareOptions opts) {
        try (Arena ar = Arena.ofConfined()) {
            byte[] x = Native.utf8(a);
            byte[] y = Native.utf8(b);
            MemorySegment xs = Native.bytes(ar, x);
            MemorySegment ys = Native.bytes(ar, y);
            MemorySegment o = options(ar, opts);
            MemorySegment eq = ar.allocate(8);
            String text = Native.outText(ar, (out, cap, needed, detail) -> Native.call("rm_fortranio_compare_text",
                xs, (long) x.length, ys, (long) y.length, o, out, cap, needed, eq, detail));
            return new CompareReport(eq.get(JAVA_INT, 0) != 0, text);
        }
    }

    /**
     * Compares two arrays of doubles of the given shape (column-major).
     *
     * @param a the first array
     * @param b the second array
     * @param shape the extent of each dimension
     * @param opts the options, or null for exact numbers
     * @return the report
     */
    public static CompareReport compareArrays(double[] a, double[] b, long[] shape, CompareOptions opts) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment xs = ar.allocate(Math.max(8L, a.length * 8L), 8);
            MemorySegment.copy(a, 0, xs, JAVA_DOUBLE, 0, a.length);
            MemorySegment ys = ar.allocate(Math.max(8L, b.length * 8L), 8);
            MemorySegment.copy(b, 0, ys, JAVA_DOUBLE, 0, b.length);
            return compareNative("rm_fortranio_compare_arrays", ar, xs, ys, a.length, shape, opts);
        }
    }

    /**
     * Compares two arrays of floats of the given shape (column-major).
     *
     * @param a the first array
     * @param b the second array
     * @param shape the extent of each dimension
     * @param opts the options, or null for exact numbers
     * @return the report
     */
    public static CompareReport compareArrays(float[] a, float[] b, long[] shape, CompareOptions opts) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment xs = ar.allocate(Math.max(4L, a.length * 4L), 4);
            MemorySegment.copy(a, 0, xs, JAVA_FLOAT, 0, a.length);
            MemorySegment ys = ar.allocate(Math.max(4L, b.length * 4L), 4);
            MemorySegment.copy(b, 0, ys, JAVA_FLOAT, 0, b.length);
            return compareNative("rm_fortranio_compare_arrays_f32", ar, xs, ys, a.length, shape, opts);
        }
    }

    private static CompareReport compareNative(String fn, Arena ar, MemorySegment xs, MemorySegment ys, long n,
            long[] shape, CompareOptions opts) {
        MemorySegment sh = ar.allocate(Math.max(8L, shape.length * 8L), 8);
        MemorySegment.copy(shape, 0, sh, JAVA_LONG, 0, shape.length);
        MemorySegment o = options(ar, opts);
        MemorySegment eq = ar.allocate(8);
        String text = Native.outText(ar, (out, cap, needed, detail) -> Native.call(fn, xs, ys, n, sh,
            (long) shape.length, o, out, cap, needed, eq, detail));
        return new CompareReport(eq.get(JAVA_INT, 0) != 0, text);
    }

    /**
     * Replays recorded calls against their own recorded outputs.
     *
     * @param cases the bytes of a capture file
     * @param absTol absolute tolerance
     * @param relTol relative tolerance
     * @return the replay report
     */
    public static CompareReport replayReport(byte[] cases, double absTol, double relTol) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment in = Native.bytes(ar, cases);
            MemorySegment eq = ar.allocate(8);
            String text = Native.outText(ar, (out, cap, needed, detail) -> Native.call("rm_fortranio_replay_report",
                in, (long) cases.length, absTol, relTol, out, cap, needed, eq, detail));
            return new CompareReport(eq.get(JAVA_INT, 0) != 0, text);
        }
    }
}
