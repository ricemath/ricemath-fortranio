package com.ricemath.fortranio;

/**
 * The result of a list-directed read.
 *
 * @param values the values read
 * @param defaulted for each value, true when a null item left it unset
 */
public record ListResult(Value[] values, boolean[] defaulted) {
}
