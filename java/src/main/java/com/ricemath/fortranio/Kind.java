package com.ricemath.fortranio;

/** The Fortran type of a {@link Value}. */
public enum Kind {
    /** 4-byte integer. */
    INT4,
    /** 8-byte integer. */
    INT8,
    /** Single real. */
    REAL4,
    /** Double real. */
    REAL8,
    /** Single complex. */
    COMPLEX4,
    /** Double complex. */
    COMPLEX8,
    /** Logical. */
    LOGICAL,
    /** Character text. */
    TEXT
}
