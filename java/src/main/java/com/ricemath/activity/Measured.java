// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

/** A number with its standard deviation, in the unit of the number.
 * For a temperature the standard deviation is a difference.
 * @param value the nominal value
 * @param stdDev the standard deviation; zero means an exact input
 */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation. */
    public Measured {
        if (Double.isNaN(stdDev) || Double.isInfinite(stdDev) || stdDev < 0) {
            throw new ActivityException(ActivityException.ErrorKind.BAD_STD_DEV, "std_dev",
                "std_dev is negative, infinite or NaN");
        }
    }

    /** Make an exact input, with standard deviation zero.
     * @param value the exact value
     * @return the measured number
     */
    public static Measured exact(double value) { return new Measured(value, 0.0); }
}
