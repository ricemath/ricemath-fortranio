package com.ricemath.fortranio;

/**
 * The result of a comparison.
 *
 * @param equal true when the inputs agree within the tolerances
 * @param text the report text
 */
public record CompareReport(boolean equal, String text) {
}
