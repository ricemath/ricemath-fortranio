package com.ricemath.fortranio;

/**
 * A tagged Fortran value. Use the factory methods to make one. To read, pass a placeholder from
 * {@link #expect(Kind)} or {@link #expectText(int)}.
 *
 * @param kind the Fortran type
 * @param i the integer or logical (1 or 0) value
 * @param re the real part, or the real value
 * @param im the imaginary part
 * @param text the text value, or null
 * @param width the text width of a placeholder
 */
public record Value(Kind kind, long i, double re, double im, String text, int width) {
    /**
     * Makes a 4-byte integer.
     *
     * @param v the value
     * @return the value
     */
    public static Value int4(int v) {
        return new Value(Kind.INT4, v, 0, 0, null, 0);
    }

    /**
     * Makes an 8-byte integer.
     *
     * @param v the value
     * @return the value
     */
    public static Value int8(long v) {
        return new Value(Kind.INT8, v, 0, 0, null, 0);
    }

    /**
     * Makes a single real.
     *
     * @param v the value
     * @return the value
     */
    public static Value real4(float v) {
        return new Value(Kind.REAL4, 0, v, 0, null, 0);
    }

    /**
     * Makes a double real.
     *
     * @param v the value
     * @return the value
     */
    public static Value real8(double v) {
        return new Value(Kind.REAL8, 0, v, 0, null, 0);
    }

    /**
     * Makes a single complex.
     *
     * @param re real part
     * @param im imaginary part
     * @return the value
     */
    public static Value complex4(float re, float im) {
        return new Value(Kind.COMPLEX4, 0, re, im, null, 0);
    }

    /**
     * Makes a double complex.
     *
     * @param re real part
     * @param im imaginary part
     * @return the value
     */
    public static Value complex8(double re, double im) {
        return new Value(Kind.COMPLEX8, 0, re, im, null, 0);
    }

    /**
     * Makes a logical.
     *
     * @param v the value
     * @return the value
     */
    public static Value logical(boolean v) {
        return new Value(Kind.LOGICAL, v ? 1 : 0, 0, 0, null, 0);
    }

    /**
     * Makes a character text.
     *
     * @param v the text
     * @return the value
     */
    public static Value text(String v) {
        return new Value(Kind.TEXT, 0, 0, 0, v, 0);
    }

    /**
     * Makes a placeholder for a value to read.
     *
     * @param kind the type to read, not TEXT
     * @return the placeholder
     */
    public static Value expect(Kind kind) {
        return new Value(kind, 0, 0, 0, null, 0);
    }

    /**
     * Makes a placeholder for a text to read.
     *
     * @param width the text width in bytes
     * @return the placeholder
     */
    public static Value expectText(int width) {
        return new Value(Kind.TEXT, 0, 0, 0, null, width);
    }

    /**
     * Returns the logical value.
     *
     * @return true when the value is a true logical
     */
    public boolean asBoolean() {
        return i != 0;
    }
}
