// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.util.List;

/** One output of an uncertain call: value, standard deviation, gradient and warnings.
 * An output can be unavailable (a jump or no single slope); reading it then throws.
 * @param value the value, with the bits of the plain result
 * @param stdDev the standard deviation of the value
 * @param gradient the partial derivatives with respect to the real inputs, in the order of the plain function
 * @param warnings the near_limit warnings; each names an input
 * @param unavailableReason the reason when the output is unavailable, else null
 */
public record MeasuredResult(double value, double stdDev, double[] gradient, List<String> warnings,
                             String unavailableReason) {
    /** Copy the arrays.
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient the gradient
     * @param warnings the warnings
     * @param unavailableReason the reason, or null
     */
    public MeasuredResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /** Test whether the output has a value.
     * @return true when the output is available
     */
    public boolean isAvailable() { return unavailableReason == null; }

    /** Return the value.
     * @return the value
     * @throws ActivityException when the output is unavailable
     */
    @Override public double value() { check(); return value; }

    /** Return the standard deviation.
     * @return the standard deviation
     * @throws ActivityException when the output is unavailable
     */
    @Override public double stdDev() { check(); return stdDev; }

    /** Return a copy of the gradient.
     * @return the gradient
     * @throws ActivityException when the output is unavailable
     */
    @Override public double[] gradient() { check(); return gradient.clone(); }

    private void check() {
        if (unavailableReason != null) {
            throw new ActivityException(ActivityException.ErrorKind.UNAVAILABLE, "", unavailableReason);
        }
    }

    @Override public String toString() {
        if (unavailableReason != null) return "unavailable: " + unavailableReason;
        return value + " +/- " + stdDev + (warnings.isEmpty() ? "" : " " + warnings);
    }
}
