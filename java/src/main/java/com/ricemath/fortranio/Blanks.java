package com.ricemath.fortranio;

/** How blanks inside a numeric field are read. */
public enum Blanks {
    /** Blanks are ignored (Fortran BN). */
    NULL,
    /** Blanks are zeros (Fortran BZ). */
    ZERO
}
