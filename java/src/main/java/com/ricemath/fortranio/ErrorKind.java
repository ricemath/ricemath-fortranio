package com.ricemath.fortranio;

/** The kind of an error reported by the C library, or by the loader. */
public enum ErrorKind {
    /** The input is not valid. */
    INVALID_INPUT,
    /** A length is wrong or a buffer is too small. */
    LENGTH,
    /** A value does not fit its type. */
    OVERFLOW,
    /** A required pointer is null. */
    NULL_POINTER,
    /** A bug in the library. */
    INTERNAL,
    /** The C library could not be loaded. */
    LIBRARY;

    static ErrorKind fromStatus(int status) {
        return switch (status) {
            case 1 -> INVALID_INPUT;
            case 2 -> LENGTH;
            case 3 -> OVERFLOW;
            case 4 -> NULL_POINTER;
            default -> INTERNAL;
        };
    }
}
