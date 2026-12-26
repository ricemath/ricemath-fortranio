package com.ricemath.fortranio;

/**
 * Options of a comparison.
 *
 * @param absTol absolute tolerance
 * @param relTol relative tolerance
 * @param printedDigits digits printed in a report
 * @param nanEqual true when two NaN values are equal
 * @param exactBlanks true when blanks must match exactly
 */
public record CompareOptions(double absTol, double relTol, int printedDigits, boolean nanEqual,
        boolean exactBlanks) {
    /**
     * Options with the given tolerances and the other options off.
     *
     * @param absTol absolute tolerance
     * @param relTol relative tolerance
     * @return the options
     */
    public static CompareOptions tolerance(double absTol, double relTol) {
        return new CompareOptions(absTol, relTol, 0, false, false);
    }
}
