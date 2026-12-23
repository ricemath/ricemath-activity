// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** A rejected native call, with the complete caller-owned C error detail. */
public final class ActivityException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error categories of the C library, in numeric order. */
    public enum ErrorKind {
        /** Success. */ OK,
        /** Invalid argument. */ INVALID_INPUT,
        /** A finite result cannot be represented. */ NO_VALUE,
        /** The solver did not converge. */ NOT_CONVERGED,
        /** A required pointer was null. */ NULL_POINTER,
        /** A native panic was caught. */ PANIC,
        /** Unrecognized error. */ UNKNOWN_ERROR,
        /** A standard deviation that is negative, infinite or NaN. */ BAD_STD_DEV,
        /** A correlation matrix that is not valid. */ BAD_CORRELATION,
        /** An output that is unavailable. */ UNAVAILABLE;

        static ErrorKind from(int value) {
            return value >= 0 && value < values().length ? values()[value] : UNKNOWN_ERROR;
        }
    }

    /** The error kind. */
    public final ErrorKind kind;
    /** Zero-based C parameter position, or -1 if absent. */
    public final int position;
    /** Bit mask of present numeric fields, as defined by the C header. */
    public final int set;
    /** Expected size, unsigned 64-bit bits; present when set bit 1 is set. */
    public final long expected;
    /** Found size, unsigned 64-bit bits; present when set bit 2 is set. */
    public final long found;
    /** Element index, unsigned 64-bit bits; present when set bit 4 is set. */
    public final long index;
    /** Expected numeric value, present when set bit 8 is set. */
    public final double expectedValue;
    /** Found numeric value, present when set bit 16 is set. */
    public final double foundValue;
    /** Core field name, empty when absent. */
    public final String field;
    /** Native reason, empty when absent. */
    public final String reason;

    ActivityException(int code, MemorySegment detail) {
        super(message(code, detail));
        kind = ErrorKind.from(code & 255);
        position = (code >>> 8) - 1;
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }

    ActivityException(ErrorKind kind, String field, String reason) {
        super(kind + " position=-1 field=" + field + " reason=" + reason);
        this.kind = kind;
        position = -1;
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0;
        foundValue = 0;
        this.field = field;
        this.reason = reason;
    }

    private static String message(int code, MemorySegment d) {
        return ErrorKind.from(code & 255) + " position=" + ((code >>> 8) - 1) +
            " field=" + d.getString(48) + " reason=" + d.getString(80) +
            " set=" + d.get(ValueLayout.JAVA_INT, 4) +
            " expected=" + Long.toUnsignedString(d.get(ValueLayout.JAVA_LONG, 8)) +
            " found=" + Long.toUnsignedString(d.get(ValueLayout.JAVA_LONG, 16)) +
            " index=" + Long.toUnsignedString(d.get(ValueLayout.JAVA_LONG, 24)) +
            " expectedValue=" + d.get(ValueLayout.JAVA_DOUBLE, 32) +
            " foundValue=" + d.get(ValueLayout.JAVA_DOUBLE, 40);
    }
}
