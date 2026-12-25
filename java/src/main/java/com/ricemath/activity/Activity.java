// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;

/** Activity coefficients, excess Gibbs energies, derivatives and phase pressures.
 * All model data belongs to the caller. Each call owns a confined native arena.
 */
public final class Activity {
    private Activity() {}

    /** The molar gas constant in J/(mol K). */
    public static final double GAS_CONSTANT = 8.31446261815324;

    /** Activity logarithms evaluated synchronously by a pressure solve. */
    @FunctionalInterface
    public interface ActivityCallback {
        /** Fill one dimensionless logarithm per component.
         * @param amounts mole amounts
         * @param out output logarithms
         */
        void evaluate(double[] amounts, double[] out);
    }

    /** Single precision activity callback. */
    @FunctionalInterface
    public interface ActivityCallbackF32 {
        /** Fill one dimensionless logarithm per component.
         * @param amounts mole amounts
         * @param out output logarithms
         */
        void evaluate(float[] amounts, float[] out);
    }

    /** A pressure and the corresponding phase composition.
     * @param pressure pressure in the saturation pressure unit
     * @param fractions mole fractions of the other phase
     */
    public record Pressure(double pressure, double[] fractions) {}

    /** A single precision pressure and corresponding composition.
     * @param pressure pressure in the saturation pressure unit
     * @param fractions mole fractions of the other phase
     */
    public record PressureF32(float pressure, float[] fractions) {}

    /** Caller supplied Interaction parameters. Arrays are copied into native memory for each call.
     * @param n the n input (SI units as described in the user page)
     * @param a the a input (SI units as described in the user page)
     * @param b the b input (SI units as described in the user page)
     * @param e the e input (SI units as described in the user page)
     * @param f the f input (SI units as described in the user page)
     */
    public record Interaction(long n, double[] a, double[] b, double[] e, double[] f) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(72, 8);
            result.set(NativeSupport.SIZE, 0, n);
            result.set(NativeSupport.ADDRESS, 8, NativeSupport.array(arena, a));
            result.set(NativeSupport.SIZE, 16, a.length);
            result.set(NativeSupport.ADDRESS, 24, NativeSupport.array(arena, b));
            result.set(NativeSupport.SIZE, 32, b.length);
            result.set(NativeSupport.ADDRESS, 40, NativeSupport.array(arena, e));
            result.set(NativeSupport.SIZE, 48, e.length);
            result.set(NativeSupport.ADDRESS, 56, NativeSupport.array(arena, f));
            result.set(NativeSupport.SIZE, 64, f.length);
            return result;
        }
    }

    /** Caller supplied InteractionF32 parameters. Arrays are copied into native memory for each call.
     * @param n the n input (SI units as described in the user page)
     * @param a the a input (SI units as described in the user page)
     * @param b the b input (SI units as described in the user page)
     * @param e the e input (SI units as described in the user page)
     * @param f the f input (SI units as described in the user page)
     */
    public record InteractionF32(long n, float[] a, float[] b, float[] e, float[] f) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(72, 8);
            result.set(NativeSupport.SIZE, 0, n);
            result.set(NativeSupport.ADDRESS, 8, NativeSupport.array(arena, a));
            result.set(NativeSupport.SIZE, 16, a.length);
            result.set(NativeSupport.ADDRESS, 24, NativeSupport.array(arena, b));
            result.set(NativeSupport.SIZE, 32, b.length);
            result.set(NativeSupport.ADDRESS, 40, NativeSupport.array(arena, e));
            result.set(NativeSupport.SIZE, 48, e.length);
            result.set(NativeSupport.ADDRESS, 56, NativeSupport.array(arena, f));
            result.set(NativeSupport.SIZE, 64, f.length);
            return result;
        }
    }

    /** Caller supplied Nrtl parameters. Arrays are copied into native memory for each call.
     * @param tau the tau input (SI units as described in the user page)
     * @param alpha the alpha input (SI units as described in the user page)
     */
    public record Nrtl(Interaction tau, double[] alpha) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(88, 8);
            MemorySegment.copy(tau.encode(arena), 0, result, 0, 72);
            result.set(NativeSupport.ADDRESS, 72, NativeSupport.array(arena, alpha));
            result.set(NativeSupport.SIZE, 80, alpha.length);
            return result;
        }
    }

    /** Caller supplied NrtlF32 parameters. Arrays are copied into native memory for each call.
     * @param tau the tau input (SI units as described in the user page)
     * @param alpha the alpha input (SI units as described in the user page)
     */
    public record NrtlF32(InteractionF32 tau, float[] alpha) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(88, 8);
            MemorySegment.copy(tau.encode(arena), 0, result, 0, 72);
            result.set(NativeSupport.ADDRESS, 72, NativeSupport.array(arena, alpha));
            result.set(NativeSupport.SIZE, 80, alpha.length);
            return result;
        }
    }

    /** Caller supplied Uniquac parameters. Arrays are copied into native memory for each call.
     * @param tau the tau input (SI units as described in the user page)
     * @param r the r input (SI units as described in the user page)
     * @param q the q input (SI units as described in the user page)
     */
    public record Uniquac(Interaction tau, double[] r, double[] q) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(104, 8);
            MemorySegment.copy(tau.encode(arena), 0, result, 0, 72);
            result.set(NativeSupport.ADDRESS, 72, NativeSupport.array(arena, r));
            result.set(NativeSupport.SIZE, 80, r.length);
            result.set(NativeSupport.ADDRESS, 88, NativeSupport.array(arena, q));
            result.set(NativeSupport.SIZE, 96, q.length);
            return result;
        }
    }

    /** Caller supplied UniquacF32 parameters. Arrays are copied into native memory for each call.
     * @param tau the tau input (SI units as described in the user page)
     * @param r the r input (SI units as described in the user page)
     * @param q the q input (SI units as described in the user page)
     */
    public record UniquacF32(InteractionF32 tau, float[] r, float[] q) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(104, 8);
            MemorySegment.copy(tau.encode(arena), 0, result, 0, 72);
            result.set(NativeSupport.ADDRESS, 72, NativeSupport.array(arena, r));
            result.set(NativeSupport.SIZE, 80, r.length);
            result.set(NativeSupport.ADDRESS, 88, NativeSupport.array(arena, q));
            result.set(NativeSupport.SIZE, 96, q.length);
            return result;
        }
    }

    /** Caller supplied Regular parameters. Arrays are copied into native memory for each call.
     * @param v the v input (SI units as described in the user page)
     * @param delta the delta input (SI units as described in the user page)
     */
    public record Regular(double[] v, double[] delta) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(32, 8);
            result.set(NativeSupport.ADDRESS, 0, NativeSupport.array(arena, v));
            result.set(NativeSupport.SIZE, 8, v.length);
            result.set(NativeSupport.ADDRESS, 16, NativeSupport.array(arena, delta));
            result.set(NativeSupport.SIZE, 24, delta.length);
            return result;
        }
    }

    /** Caller supplied RegularF32 parameters. Arrays are copied into native memory for each call.
     * @param v the v input (SI units as described in the user page)
     * @param delta the delta input (SI units as described in the user page)
     */
    public record RegularF32(float[] v, float[] delta) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(32, 8);
            result.set(NativeSupport.ADDRESS, 0, NativeSupport.array(arena, v));
            result.set(NativeSupport.SIZE, 8, v.length);
            result.set(NativeSupport.ADDRESS, 16, NativeSupport.array(arena, delta));
            result.set(NativeSupport.SIZE, 24, delta.length);
            return result;
        }
    }

    /** Caller supplied Groups parameters. Arrays are copied into native memory for each call.
     * @param n the n input (SI units as described in the user page)
     * @param m the m input (SI units as described in the user page)
     * @param r the r input (SI units as described in the user page)
     * @param q the q input (SI units as described in the user page)
     * @param main the main input (SI units as described in the user page)
     * @param nu the nu input (SI units as described in the user page)
     */
    public record Groups(long n, long m, double[] r, double[] q, long[] main, double[] nu) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(80, 8);
            result.set(NativeSupport.SIZE, 0, n);
            result.set(NativeSupport.SIZE, 8, m);
            result.set(NativeSupport.ADDRESS, 16, NativeSupport.array(arena, r));
            result.set(NativeSupport.SIZE, 24, r.length);
            result.set(NativeSupport.ADDRESS, 32, NativeSupport.array(arena, q));
            result.set(NativeSupport.SIZE, 40, q.length);
            result.set(NativeSupport.ADDRESS, 48, NativeSupport.array(arena, main));
            result.set(NativeSupport.SIZE, 56, main.length);
            result.set(NativeSupport.ADDRESS, 64, NativeSupport.array(arena, nu));
            result.set(NativeSupport.SIZE, 72, nu.length);
            return result;
        }
    }

    /** Caller supplied GroupsF32 parameters. Arrays are copied into native memory for each call.
     * @param n the n input (SI units as described in the user page)
     * @param m the m input (SI units as described in the user page)
     * @param r the r input (SI units as described in the user page)
     * @param q the q input (SI units as described in the user page)
     * @param main the main input (SI units as described in the user page)
     * @param nu the nu input (SI units as described in the user page)
     */
    public record GroupsF32(long n, long m, float[] r, float[] q, long[] main, float[] nu) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(80, 8);
            result.set(NativeSupport.SIZE, 0, n);
            result.set(NativeSupport.SIZE, 8, m);
            result.set(NativeSupport.ADDRESS, 16, NativeSupport.array(arena, r));
            result.set(NativeSupport.SIZE, 24, r.length);
            result.set(NativeSupport.ADDRESS, 32, NativeSupport.array(arena, q));
            result.set(NativeSupport.SIZE, 40, q.length);
            result.set(NativeSupport.ADDRESS, 48, NativeSupport.array(arena, main));
            result.set(NativeSupport.SIZE, 56, main.length);
            result.set(NativeSupport.ADDRESS, 64, NativeSupport.array(arena, nu));
            result.set(NativeSupport.SIZE, 72, nu.length);
            return result;
        }
    }

    /** Caller supplied Unifac parameters. Arrays are copied into native memory for each call.
     * @param groups the groups input (SI units as described in the user page)
     * @param psi the psi input (SI units as described in the user page)
     */
    public record Unifac(Groups groups, Interaction psi) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(152, 8);
            MemorySegment.copy(groups.encode(arena), 0, result, 0, 80);
            MemorySegment.copy(psi.encode(arena), 0, result, 80, 72);
            return result;
        }
    }

    /** Caller supplied UnifacF32 parameters. Arrays are copied into native memory for each call.
     * @param groups the groups input (SI units as described in the user page)
     * @param psi the psi input (SI units as described in the user page)
     */
    public record UnifacF32(GroupsF32 groups, InteractionF32 psi) {
        MemorySegment encode(Arena arena) {
            var result = arena.allocate(152, 8);
            MemorySegment.copy(groups.encode(arena), 0, result, 0, 80);
            MemorySegment.copy(psi.encode(arena), 0, result, 80, 72);
            return result;
        }
    }

    /** Return the native library version.
     * @return version text
     */
    public static String version() { return NativeSupport.version(); }
    /** Decode a C error code.
     * @param code C status code
     * @return the error kind
     */
    public static ActivityException.ErrorKind errorKind(int code) { return ActivityException.ErrorKind.from(NativeSupport.kindCode(code)); }
    /** Return the C spelling of an error kind.
     * @param kind error kind
     * @return the native name
     */
    public static String errorKindName(ActivityException.ErrorKind kind) { return NativeSupport.kindName(kind.ordinal()); }
    /** Call margules_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] margulesLnGamma(double a12, double a21, double x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 2);
            call.invoke("margules_ln_gamma", "dddpp", a12, a21, x1, out, call.detail);
            return call.doubleArray(out, 2);
        }
    }

    /** Call margules_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] margulesLnGamma(float a12, float a21, float x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 2);
            call.invoke("margules_ln_gamma_f32", "fffpp", a12, a21, x1, out, call.detail);
            return call.floatArray(out, 2);
        }
    }

    /** Call margules_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static double margulesGibbsExcess(double a12, double a21, double x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("margules_gibbs_excess", "dddpp", a12, a21, x1, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call margules_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static float margulesGibbsExcess(float a12, float a21, float x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("margules_gibbs_excess_f32", "fffpp", a12, a21, x1, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call van_laar_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] vanLaarLnGamma(double a12, double a21, double x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 2);
            call.invoke("van_laar_ln_gamma", "dddpp", a12, a21, x1, out, call.detail);
            return call.doubleArray(out, 2);
        }
    }

    /** Call van_laar_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] vanLaarLnGamma(float a12, float a21, float x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 2);
            call.invoke("van_laar_ln_gamma_f32", "fffpp", a12, a21, x1, out, call.detail);
            return call.floatArray(out, 2);
        }
    }

    /** Call van_laar_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static double vanLaarGibbsExcess(double a12, double a21, double x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("van_laar_gibbs_excess", "dddpp", a12, a21, x1, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call van_laar_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static float vanLaarGibbsExcess(float a12, float a21, float x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("van_laar_gibbs_excess_f32", "fffpp", a12, a21, x1, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call wilson_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param lambda the lambda input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] wilsonLnGamma(Interaction lambda, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = x.length;
            var work = call.allocate("double", workLength);
            call.invoke("wilson_ln_gamma", "pdpspspsp", call.model(lambda), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Call wilson_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param lambda the lambda input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] wilsonLnGamma(InteractionF32 lambda, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = x.length;
            var work = call.allocate("double", workLength);
            call.invoke("wilson_ln_gamma_f32", "pfpspspsp", call.model(lambda), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Call wilson_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param lambda the lambda input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double wilsonGibbsExcess(Interaction lambda, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("wilson_gibbs_excess", "pdpspp", call.model(lambda), t, call.array(x), (long) x.length, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call wilson_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param lambda the lambda input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float wilsonGibbsExcess(InteractionF32 lambda, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("wilson_gibbs_excess_f32", "pfpspp", call.model(lambda), t, call.array(x), (long) x.length, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call nrtl_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] nrtlLnGamma(Nrtl model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("nrtl_ln_gamma", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Call nrtl_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] nrtlLnGamma(NrtlF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("nrtl_ln_gamma_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Call nrtl_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double nrtlGibbsExcess(Nrtl model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("nrtl_gibbs_excess", "pdpspp", call.model(model), t, call.array(x), (long) x.length, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call nrtl_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float nrtlGibbsExcess(NrtlF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("nrtl_gibbs_excess_f32", "pfpspp", call.model(model), t, call.array(x), (long) x.length, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call uniquac_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] uniquacLnGamma(Uniquac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = x.length;
            var work = call.allocate("double", workLength);
            call.invoke("uniquac_ln_gamma", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Call uniquac_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] uniquacLnGamma(UniquacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = x.length;
            var work = call.allocate("double", workLength);
            call.invoke("uniquac_ln_gamma_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Call uniquac_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double uniquacGibbsExcess(Uniquac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("uniquac_gibbs_excess", "pdpspp", call.model(model), t, call.array(x), (long) x.length, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call uniquac_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float uniquacGibbsExcess(UniquacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("uniquac_gibbs_excess_f32", "pfpspp", call.model(model), t, call.array(x), (long) x.length, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call regular_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] regularLnGamma(Regular model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            call.invoke("regular_ln_gamma", "pdpspsp", call.model(model), t, call.array(x), (long) x.length, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Call regular_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] regularLnGamma(RegularF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            call.invoke("regular_ln_gamma_f32", "pfpspsp", call.model(model), t, call.array(x), (long) x.length, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Call regular_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double regularGibbsExcess(Regular model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("regular_gibbs_excess", "pdpspp", call.model(model), t, call.array(x), (long) x.length, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call regular_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float regularGibbsExcess(RegularF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("regular_gibbs_excess_f32", "pfpspp", call.model(model), t, call.array(x), (long) x.length, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call regular_flory_huggins_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] regularFloryHugginsLnGamma(Regular model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            call.invoke("regular_flory_huggins_ln_gamma", "pdpspsp", call.model(model), t, call.array(x), (long) x.length, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Call regular_flory_huggins_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] regularFloryHugginsLnGamma(RegularF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            call.invoke("regular_flory_huggins_ln_gamma_f32", "pfpspsp", call.model(model), t, call.array(x), (long) x.length, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Call regular_flory_huggins_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double regularFloryHugginsGibbsExcess(Regular model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("regular_flory_huggins_gibbs_excess", "pdpspp", call.model(model), t, call.array(x), (long) x.length, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call regular_flory_huggins_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float regularFloryHugginsGibbsExcess(RegularF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("regular_flory_huggins_gibbs_excess_f32", "pfpspp", call.model(model), t, call.array(x), (long) x.length, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call unifac_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] unifacLnGamma(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = Math.addExact(x.length, Math.multiplyExact(3, model.groups().r().length));
            var work = call.allocate("double", workLength);
            call.invoke("unifac_ln_gamma", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Call unifac_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] unifacLnGamma(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = Math.addExact(x.length, Math.multiplyExact(3, model.groups().r().length));
            var work = call.allocate("double", workLength);
            call.invoke("unifac_ln_gamma_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Call unifac_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double unifacGibbsExcess(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            long workLength = Math.addExact(x.length, Math.multiplyExact(3, model.groups().r().length));
            var work = call.allocate("double", workLength);
            call.invoke("unifac_gibbs_excess", "pdpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call unifac_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float unifacGibbsExcess(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            long workLength = Math.addExact(x.length, Math.multiplyExact(3, model.groups().r().length));
            var work = call.allocate("double", workLength);
            call.invoke("unifac_gibbs_excess_f32", "pfpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call unifac_dortmund_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] unifacDortmundLnGamma(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = Math.addExact(x.length, Math.multiplyExact(3, model.groups().r().length));
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_ln_gamma", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Call unifac_dortmund_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] unifacDortmundLnGamma(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = Math.addExact(x.length, Math.multiplyExact(3, model.groups().r().length));
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_ln_gamma_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Call unifac_dortmund_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double unifacDortmundGibbsExcess(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            long workLength = Math.addExact(x.length, Math.multiplyExact(3, model.groups().r().length));
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_gibbs_excess", "pdpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call unifac_dortmund_gibbs_excess; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float unifacDortmundGibbsExcess(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            long workLength = Math.addExact(x.length, Math.multiplyExact(3, model.groups().r().length));
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_gibbs_excess_f32", "pfpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call unifac_work_len; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param n the n input; see the user page for units
     * @param g the g input; see the user page for units
     * @return the computed value(s)
     */
    public static long unifacWorkLen(long n, long g) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("size_t", 1);
            call.invoke("unifac_work_len", "sspp", n, g, out, call.detail);
            return out.get(NativeSupport.SIZE, 0);
        }
    }

    /** Call unifac_dt_work_len; the scratch length is 7 * g.
     * @param g the number of subgroups
     * @return the required scratch length
     */
    public static long unifacDtWorkLen(long g) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("size_t", 1);
            call.invoke("unifac_dt_work_len", "spp", g, out, call.detail);
            return out.get(NativeSupport.SIZE, 0);
        }
    }

    /** Call unifac_dn_work_len; the scratch length is 6 * g.
     * @param g the number of subgroups
     * @return the required scratch length
     */
    public static long unifacDnWorkLen(long g) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("size_t", 1);
            call.invoke("unifac_dn_work_len", "spp", g, out, call.detail);
            return out.get(NativeSupport.SIZE, 0);
        }
    }

    /** Call margules_ln_gamma_dx; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] margulesLnGammaDx(double a12, double a21, double x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 2);
            call.invoke("margules_ln_gamma_dx", "dddpp", a12, a21, x1, out, call.detail);
            return call.doubleArray(out, 2);
        }
    }

    /** Call margules_ln_gamma_dx; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] margulesLnGammaDx(float a12, float a21, float x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 2);
            call.invoke("margules_ln_gamma_dx_f32", "fffpp", a12, a21, x1, out, call.detail);
            return call.floatArray(out, 2);
        }
    }

    /** Call margules_stability; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static double margulesStability(double a12, double a21, double x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("margules_stability", "dddpp", a12, a21, x1, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call margules_stability; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static float margulesStability(float a12, float a21, float x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("margules_stability_f32", "fffpp", a12, a21, x1, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call van_laar_ln_gamma_dx; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] vanLaarLnGammaDx(double a12, double a21, double x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 2);
            call.invoke("van_laar_ln_gamma_dx", "dddpp", a12, a21, x1, out, call.detail);
            return call.doubleArray(out, 2);
        }
    }

    /** Call van_laar_ln_gamma_dx; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] vanLaarLnGammaDx(float a12, float a21, float x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 2);
            call.invoke("van_laar_ln_gamma_dx_f32", "fffpp", a12, a21, x1, out, call.detail);
            return call.floatArray(out, 2);
        }
    }

    /** Call van_laar_stability; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static double vanLaarStability(double a12, double a21, double x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("van_laar_stability", "dddpp", a12, a21, x1, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call van_laar_stability; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a12 the a12 input; see the user page for units
     * @param a21 the a21 input; see the user page for units
     * @param x1 the x1 input; see the user page for units
     * @return the computed value(s)
     */
    public static float vanLaarStability(float a12, float a21, float x1) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("van_laar_stability_f32", "fffpp", a12, a21, x1, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call nrtl_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] nrtlLnGammaDn(Nrtl model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", Math.multiplyExact(x.length, x.length));
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("nrtl_ln_gamma_dn", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.doubleArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Call nrtl_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] nrtlLnGammaDn(NrtlF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", Math.multiplyExact(x.length, x.length));
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("nrtl_ln_gamma_dn_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.floatArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Call regular_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] regularLnGammaDn(Regular model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", Math.multiplyExact(x.length, x.length));
            call.invoke("regular_ln_gamma_dn", "pdpspsp", call.model(model), t, call.array(x), (long) x.length, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.doubleArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Call regular_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] regularLnGammaDn(RegularF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", Math.multiplyExact(x.length, x.length));
            call.invoke("regular_ln_gamma_dn_f32", "pfpspsp", call.model(model), t, call.array(x), (long) x.length, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.floatArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Call regular_flory_huggins_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] regularFloryHugginsLnGammaDn(Regular model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", Math.multiplyExact(x.length, x.length));
            call.invoke("regular_flory_huggins_ln_gamma_dn", "pdpspsp", call.model(model), t, call.array(x), (long) x.length, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.doubleArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Call regular_flory_huggins_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] regularFloryHugginsLnGammaDn(RegularF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", Math.multiplyExact(x.length, x.length));
            call.invoke("regular_flory_huggins_ln_gamma_dn_f32", "pfpspsp", call.model(model), t, call.array(x), (long) x.length, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.floatArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Call uniquac_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static double[] uniquacLnGammaDn(Uniquac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", Math.multiplyExact(x.length, x.length));
            long workLength = x.length;
            var work = call.allocate("double", workLength);
            call.invoke("uniquac_ln_gamma_dn", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.doubleArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Call uniquac_ln_gamma_dn; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param model the model input; see the user page for units
     * @param t the t input; see the user page for units
     * @param x the x input; see the user page for units
     * @return the computed value(s)
     */
    public static float[] uniquacLnGammaDn(UniquacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", Math.multiplyExact(x.length, x.length));
            long workLength = x.length;
            var work = call.allocate("double", workLength);
            call.invoke("uniquac_ln_gamma_dn_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.floatArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Call bubble_pressure; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param psat the psat input; see the user page for units
     * @param x the x input; see the user page for units
     * @param lnGamma the lnGamma input; see the user page for units
     * @return the pressure and phase fractions
     */
    public static Pressure bubblePressure(double[] psat, double[] x, ActivityCallback lnGamma) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            var phase = call.allocate("double", psat.length);
            var callback = call.callback(lnGamma);
            call.invoke("bubble_pressure", "pspsppspp", call.array(psat), (long) psat.length, call.array(x), (long) psat.length, callback, phase, (long) psat.length, out, call.detail);
            return new Pressure(call.doubleValue(out), call.doubleArray(phase, psat.length));
        }
    }

    /** Call bubble_pressure; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param psat the psat input; see the user page for units
     * @param x the x input; see the user page for units
     * @param lnGamma the lnGamma input; see the user page for units
     * @return the pressure and phase fractions
     */
    public static PressureF32 bubblePressure(float[] psat, float[] x, ActivityCallbackF32 lnGamma) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            var phase = call.allocate("float", psat.length);
            var callback = call.callbackF32(lnGamma);
            call.invoke("bubble_pressure_f32", "pspsppspp", call.array(psat), (long) psat.length, call.array(x), (long) psat.length, callback, phase, (long) psat.length, out, call.detail);
            return new PressureF32(call.floatValue(out), call.floatArray(phase, psat.length));
        }
    }

    /** Call dew_pressure; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param psat the psat input; see the user page for units
     * @param y the y input; see the user page for units
     * @param lnGamma the lnGamma input; see the user page for units
     * @return the pressure and phase fractions
     */
    public static Pressure dewPressure(double[] psat, double[] y, ActivityCallback lnGamma) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            var phase = call.allocate("double", psat.length);
            var callback = call.callback(lnGamma);
            long workLength = psat.length;
            var work = call.allocate("double", workLength);
            call.invoke("dew_pressure", "pspsppspspp", call.array(psat), (long) psat.length, call.array(y), (long) psat.length, callback, work, workLength, phase, (long) psat.length, out, call.detail);
            return new Pressure(call.doubleValue(out), call.doubleArray(phase, psat.length));
        }
    }

    /** Call dew_pressure; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param psat the psat input; see the user page for units
     * @param y the y input; see the user page for units
     * @param lnGamma the lnGamma input; see the user page for units
     * @return the pressure and phase fractions
     */
    public static PressureF32 dewPressure(float[] psat, float[] y, ActivityCallbackF32 lnGamma) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            var phase = call.allocate("float", psat.length);
            var callback = call.callbackF32(lnGamma);
            long workLength = psat.length;
            var work = call.allocate("float", workLength);
            call.invoke("dew_pressure_f32", "pspsppspspp", call.array(psat), (long) psat.length, call.array(y), (long) psat.length, callback, work, workLength, phase, (long) psat.length, out, call.detail);
            return new PressureF32(call.floatValue(out), call.floatArray(phase, psat.length));
        }
    }

    /** Call dhll_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a the a input; see the user page for units
     * @param zPlus the zPlus input; see the user page for units
     * @param zMinus the zMinus input; see the user page for units
     * @param ionicStrength the ionicStrength input; see the user page for units
     * @return the computed value(s)
     */
    public static double dhllLnGamma(double a, double zPlus, double zMinus, double ionicStrength) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("dhll_ln_gamma", "ddddpp", a, zPlus, zMinus, ionicStrength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call dhll_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a the a input; see the user page for units
     * @param zPlus the zPlus input; see the user page for units
     * @param zMinus the zMinus input; see the user page for units
     * @param ionicStrength the ionicStrength input; see the user page for units
     * @return the computed value(s)
     */
    public static float dhllLnGamma(float a, float zPlus, float zMinus, float ionicStrength) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("dhll_ln_gamma_f32", "ffffpp", a, zPlus, zMinus, ionicStrength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call edh_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a the a input; see the user page for units
     * @param ba the ba input; see the user page for units
     * @param zPlus the zPlus input; see the user page for units
     * @param zMinus the zMinus input; see the user page for units
     * @param ionicStrength the ionicStrength input; see the user page for units
     * @return the computed value(s)
     */
    public static double edhLnGamma(double a, double ba, double zPlus, double zMinus, double ionicStrength) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("edh_ln_gamma", "dddddpp", a, ba, zPlus, zMinus, ionicStrength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call edh_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a the a input; see the user page for units
     * @param ba the ba input; see the user page for units
     * @param zPlus the zPlus input; see the user page for units
     * @param zMinus the zMinus input; see the user page for units
     * @param ionicStrength the ionicStrength input; see the user page for units
     * @return the computed value(s)
     */
    public static float edhLnGamma(float a, float ba, float zPlus, float zMinus, float ionicStrength) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("edh_ln_gamma_f32", "fffffpp", a, ba, zPlus, zMinus, ionicStrength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call davies_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a the a input; see the user page for units
     * @param zPlus the zPlus input; see the user page for units
     * @param zMinus the zMinus input; see the user page for units
     * @param ionicStrength the ionicStrength input; see the user page for units
     * @return the computed value(s)
     */
    public static double daviesLnGamma(double a, double zPlus, double zMinus, double ionicStrength) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("davies_ln_gamma", "ddddpp", a, zPlus, zMinus, ionicStrength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call davies_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param a the a input; see the user page for units
     * @param zPlus the zPlus input; see the user page for units
     * @param zMinus the zMinus input; see the user page for units
     * @param ionicStrength the ionicStrength input; see the user page for units
     * @return the computed value(s)
     */
    public static float daviesLnGamma(float a, float zPlus, float zMinus, float ionicStrength) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("davies_ln_gamma_f32", "ffffpp", a, zPlus, zMinus, ionicStrength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call pitzer_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param aPhi the aPhi input; see the user page for units
     * @param beta0 the beta0 input; see the user page for units
     * @param beta1 the beta1 input; see the user page for units
     * @param cPhi the cPhi input; see the user page for units
     * @param alpha the alpha input; see the user page for units
     * @param zM the zM input; see the user page for units
     * @param zX the zX input; see the user page for units
     * @param nuM the nuM input; see the user page for units
     * @param nuX the nuX input; see the user page for units
     * @param molality the molality input; see the user page for units
     * @return the computed value(s)
     */
    public static double pitzerLnGamma(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("pitzer_ln_gamma", "ddddddddddpp", aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call pitzer_ln_gamma; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param aPhi the aPhi input; see the user page for units
     * @param beta0 the beta0 input; see the user page for units
     * @param beta1 the beta1 input; see the user page for units
     * @param cPhi the cPhi input; see the user page for units
     * @param alpha the alpha input; see the user page for units
     * @param zM the zM input; see the user page for units
     * @param zX the zX input; see the user page for units
     * @param nuM the nuM input; see the user page for units
     * @param nuX the nuX input; see the user page for units
     * @param molality the molality input; see the user page for units
     * @return the computed value(s)
     */
    public static float pitzerLnGamma(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("pitzer_ln_gamma_f32", "ffffffffffpp", aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call pitzer_osmotic_coefficient; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param aPhi the aPhi input; see the user page for units
     * @param beta0 the beta0 input; see the user page for units
     * @param beta1 the beta1 input; see the user page for units
     * @param cPhi the cPhi input; see the user page for units
     * @param alpha the alpha input; see the user page for units
     * @param zM the zM input; see the user page for units
     * @param zX the zX input; see the user page for units
     * @param nuM the nuM input; see the user page for units
     * @param nuX the nuX input; see the user page for units
     * @param molality the molality input; see the user page for units
     * @return the computed value(s)
     */
    public static double pitzerOsmoticCoefficient(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            call.invoke("pitzer_osmotic_coefficient", "ddddddddddpp", aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Call pitzer_osmotic_coefficient; temperatures are K, compositions are mole amounts, energies are gE/(R T).
     * @param aPhi the aPhi input; see the user page for units
     * @param beta0 the beta0 input; see the user page for units
     * @param beta1 the beta1 input; see the user page for units
     * @param cPhi the cPhi input; see the user page for units
     * @param alpha the alpha input; see the user page for units
     * @param zM the zM input; see the user page for units
     * @param zX the zX input; see the user page for units
     * @param nuM the nuM input; see the user page for units
     * @param nuX the nuX input; see the user page for units
     * @param molality the molality input; see the user page for units
     * @return the computed value(s)
     */
    public static float pitzerOsmoticCoefficient(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            call.invoke("pitzer_osmotic_coefficient_f32", "ffffffffffpp", aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, out, call.detail);
            return call.floatValue(out);
        }
    }


    /** Temperature derivatives in 1/K.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the derivative values
     */
    public static double[] wilsonLnGammaDt(Interaction model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("wilson_ln_gamma_dt", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Temperature derivatives in 1/K.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the derivative values
     */
    public static float[] wilsonLnGammaDt(InteractionF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("wilson_ln_gamma_dt_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Molar excess enthalpy in J/mol.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return molar excess enthalpy
     */
    public static double wilsonExcessEnthalpy(Interaction model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("wilson_excess_enthalpy", "pdpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Molar excess enthalpy in J/mol.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return molar excess enthalpy
     */
    public static float wilsonExcessEnthalpy(InteractionF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("wilson_excess_enthalpy_f32", "pfpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Amount derivative matrix, dimensionless and row-major.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the derivative values
     */
    public static double[] wilsonLnGammaDn(Interaction model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", Math.multiplyExact(x.length, x.length));
            long workLength = Math.multiplyExact(1, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("wilson_ln_gamma_dn", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.doubleArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Amount derivative matrix, dimensionless and row-major.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the derivative values
     */
    public static float[] wilsonLnGammaDn(InteractionF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", Math.multiplyExact(x.length, x.length));
            long workLength = Math.multiplyExact(1, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("wilson_ln_gamma_dn_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.floatArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Temperature derivatives in 1/K.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @param alphaDt derivative of alpha at t, in 1/K, n by n row-major
     * @return the derivative values
     */
    public static double[] nrtlLnGammaDt(Nrtl model, double t, double[] x, double[] alphaDt) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = Math.multiplyExact(4, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("nrtl_ln_gamma_dt", "pdpspspspsp", call.model(model), t, call.array(x), (long) x.length, call.array(alphaDt), (long) alphaDt.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Temperature derivatives in 1/K.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @param alphaDt derivative of alpha at t, in 1/K, n by n row-major
     * @return the derivative values
     */
    public static float[] nrtlLnGammaDt(NrtlF32 model, float t, float[] x, float[] alphaDt) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = Math.multiplyExact(4, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("nrtl_ln_gamma_dt_f32", "pfpspspspsp", call.model(model), t, call.array(x), (long) x.length, call.array(alphaDt), (long) alphaDt.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Molar excess enthalpy in J/mol.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @param alphaDt derivative of alpha at t, in 1/K, n by n row-major
     * @return molar excess enthalpy
     */
    public static double nrtlExcessEnthalpy(Nrtl model, double t, double[] x, double[] alphaDt) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            long workLength = Math.multiplyExact(4, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("nrtl_excess_enthalpy", "pdpspspspp", call.model(model), t, call.array(x), (long) x.length, call.array(alphaDt), (long) alphaDt.length, work, workLength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Molar excess enthalpy in J/mol.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @param alphaDt derivative of alpha at t, in 1/K, n by n row-major
     * @return molar excess enthalpy
     */
    public static float nrtlExcessEnthalpy(NrtlF32 model, float t, float[] x, float[] alphaDt) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            long workLength = Math.multiplyExact(4, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("nrtl_excess_enthalpy_f32", "pfpspspspp", call.model(model), t, call.array(x), (long) x.length, call.array(alphaDt), (long) alphaDt.length, work, workLength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Temperature derivatives in 1/K.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the derivative values
     */
    public static double[] uniquacLnGammaDt(Uniquac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("uniquac_ln_gamma_dt", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Temperature derivatives in 1/K.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the derivative values
     */
    public static float[] uniquacLnGammaDt(UniquacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("uniquac_ln_gamma_dt_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Molar excess enthalpy in J/mol.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return molar excess enthalpy
     */
    public static double uniquacExcessEnthalpy(Uniquac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("uniquac_excess_enthalpy", "pdpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Molar excess enthalpy in J/mol.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return molar excess enthalpy
     */
    public static float uniquacExcessEnthalpy(UniquacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            long workLength = Math.multiplyExact(2, x.length);
            var work = call.allocate("double", workLength);
            call.invoke("uniquac_excess_enthalpy_f32", "pfpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** UNIFAC temperature derivatives in 1/K; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static double[] unifacLnGammaDt(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = Math.multiplyExact(7, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_ln_gamma_dt", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** UNIFAC temperature derivatives in 1/K; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static float[] unifacLnGammaDt(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = Math.multiplyExact(7, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_ln_gamma_dt_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** UNIFAC composition derivative matrix, row-major, n by n; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static double[] unifacLnGammaDn(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", Math.multiplyExact(x.length, x.length));
            long workLength = Math.multiplyExact(6, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_ln_gamma_dn", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.doubleArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** UNIFAC composition derivative matrix, row-major, n by n; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static float[] unifacLnGammaDn(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", Math.multiplyExact(x.length, x.length));
            long workLength = Math.multiplyExact(6, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_ln_gamma_dn_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.floatArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** UNIFAC molar excess enthalpy in J/mol; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static double unifacExcessEnthalpy(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            long workLength = Math.multiplyExact(7, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_excess_enthalpy", "pdpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** UNIFAC molar excess enthalpy in J/mol; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static float unifacExcessEnthalpy(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            long workLength = Math.multiplyExact(7, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_excess_enthalpy_f32", "pfpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Dortmund UNIFAC temperature derivatives in 1/K; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static double[] unifacDortmundLnGammaDt(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", x.length);
            long workLength = Math.multiplyExact(7, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_ln_gamma_dt", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.doubleArray(out, x.length);
        }
    }

    /** Dortmund UNIFAC temperature derivatives in 1/K; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static float[] unifacDortmundLnGammaDt(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", x.length);
            long workLength = Math.multiplyExact(7, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_ln_gamma_dt_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (x.length), call.detail);
            return call.floatArray(out, x.length);
        }
    }

    /** Dortmund UNIFAC composition derivative matrix, row-major, n by n; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static double[] unifacDortmundLnGammaDn(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", Math.multiplyExact(x.length, x.length));
            long workLength = Math.multiplyExact(6, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_ln_gamma_dn", "pdpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.doubleArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Dortmund UNIFAC composition derivative matrix, row-major, n by n; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static float[] unifacDortmundLnGammaDn(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", Math.multiplyExact(x.length, x.length));
            long workLength = Math.multiplyExact(6, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_ln_gamma_dn_f32", "pfpspspsp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, (long) (Math.multiplyExact(x.length, x.length)), call.detail);
            return call.floatArray(out, Math.multiplyExact(x.length, x.length));
        }
    }

    /** Dortmund UNIFAC molar excess enthalpy in J/mol; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static double unifacDortmundExcessEnthalpy(Unifac model, double t, double[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("double", 1);
            long workLength = Math.multiplyExact(7, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_excess_enthalpy", "pdpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.doubleValue(out);
        }
    }

    /** Dortmund UNIFAC molar excess enthalpy in J/mol; the temperature is in K and the amounts are mole amounts.
     * @param model caller supplied model parameters
     * @param t temperature in K
     * @param x mole amounts
     * @return the computed value(s)
     */
    public static float unifacDortmundExcessEnthalpy(UnifacF32 model, float t, float[] x) {
        try (var call = new NativeSupport.Call()) {
            var out = call.allocate("float", 1);
            long workLength = Math.multiplyExact(7, model.groups().r().length);
            var work = call.allocate("double", workLength);
            call.invoke("unifac_dortmund_excess_enthalpy_f32", "pfpspspp", call.model(model), t, call.array(x), (long) x.length, work, workLength, out, call.detail);
            return call.floatValue(out);
        }
    }

    /** Call margules_ln_gamma with measured inputs; the value has the bits of the plain call.
     * @param a12 the measured input; a count takes Measured.exact
     * @param a21 the measured input; a count takes Measured.exact
     * @param x1 the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] margulesLnGamma(Measured a12, Measured a21, Measured x1) {
        return UncertainSupport.run("margules_ln_gamma", 2, new String[] {"a12", "a21", "x1"}, "rrr", a12, a21, x1);
    }

    /** Lower-level form of margulesLnGamma with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] margulesLnGammaPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return UncertainSupport.propagate("margules_ln_gamma", 2, new String[] {"a12", "a21", "x1"}, "rrr", value, stdDev, new double[] {}, correlation);
    }

    /** Call margules_gibbs_excess with measured inputs; the value has the bits of the plain call.
     * @param a12 the measured input; a count takes Measured.exact
     * @param a21 the measured input; a count takes Measured.exact
     * @param x1 the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult margulesGibbsExcess(Measured a12, Measured a21, Measured x1) {
        return UncertainSupport.run("margules_gibbs_excess", 1, new String[] {"a12", "a21", "x1"}, "rrr", a12, a21, x1)[0];
    }

    /** Lower-level form of margulesGibbsExcess with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] margulesGibbsExcessPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return UncertainSupport.propagate("margules_gibbs_excess", 1, new String[] {"a12", "a21", "x1"}, "rrr", value, stdDev, new double[] {}, correlation);
    }

    /** Call margules_ln_gamma_dx with measured inputs; the value has the bits of the plain call.
     * @param a12 the measured input; a count takes Measured.exact
     * @param a21 the measured input; a count takes Measured.exact
     * @param x1 the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] margulesLnGammaDx(Measured a12, Measured a21, Measured x1) {
        return UncertainSupport.run("margules_ln_gamma_dx", 2, new String[] {"a12", "a21", "x1"}, "rrr", a12, a21, x1);
    }

    /** Lower-level form of margulesLnGammaDx with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] margulesLnGammaDxPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return UncertainSupport.propagate("margules_ln_gamma_dx", 2, new String[] {"a12", "a21", "x1"}, "rrr", value, stdDev, new double[] {}, correlation);
    }

    /** Call margules_stability with measured inputs; the value has the bits of the plain call.
     * @param a12 the measured input; a count takes Measured.exact
     * @param a21 the measured input; a count takes Measured.exact
     * @param x1 the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult margulesStability(Measured a12, Measured a21, Measured x1) {
        return UncertainSupport.run("margules_stability", 1, new String[] {"a12", "a21", "x1"}, "rrr", a12, a21, x1)[0];
    }

    /** Lower-level form of margulesStability with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] margulesStabilityPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return UncertainSupport.propagate("margules_stability", 1, new String[] {"a12", "a21", "x1"}, "rrr", value, stdDev, new double[] {}, correlation);
    }

    /** Call van_laar_ln_gamma with measured inputs; the value has the bits of the plain call.
     * @param a12 the measured input; a count takes Measured.exact
     * @param a21 the measured input; a count takes Measured.exact
     * @param x1 the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] vanLaarLnGamma(Measured a12, Measured a21, Measured x1) {
        return UncertainSupport.run("van_laar_ln_gamma", 2, new String[] {"a12", "a21", "x1"}, "rrr", a12, a21, x1);
    }

    /** Lower-level form of vanLaarLnGamma with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] vanLaarLnGammaPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return UncertainSupport.propagate("van_laar_ln_gamma", 2, new String[] {"a12", "a21", "x1"}, "rrr", value, stdDev, new double[] {}, correlation);
    }

    /** Call van_laar_gibbs_excess with measured inputs; the value has the bits of the plain call.
     * @param a12 the measured input; a count takes Measured.exact
     * @param a21 the measured input; a count takes Measured.exact
     * @param x1 the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult vanLaarGibbsExcess(Measured a12, Measured a21, Measured x1) {
        return UncertainSupport.run("van_laar_gibbs_excess", 1, new String[] {"a12", "a21", "x1"}, "rrr", a12, a21, x1)[0];
    }

    /** Lower-level form of vanLaarGibbsExcess with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] vanLaarGibbsExcessPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return UncertainSupport.propagate("van_laar_gibbs_excess", 1, new String[] {"a12", "a21", "x1"}, "rrr", value, stdDev, new double[] {}, correlation);
    }

    /** Call van_laar_ln_gamma_dx with measured inputs; the value has the bits of the plain call.
     * @param a12 the measured input; a count takes Measured.exact
     * @param a21 the measured input; a count takes Measured.exact
     * @param x1 the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] vanLaarLnGammaDx(Measured a12, Measured a21, Measured x1) {
        return UncertainSupport.run("van_laar_ln_gamma_dx", 2, new String[] {"a12", "a21", "x1"}, "rrr", a12, a21, x1);
    }

    /** Lower-level form of vanLaarLnGammaDx with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] vanLaarLnGammaDxPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return UncertainSupport.propagate("van_laar_ln_gamma_dx", 2, new String[] {"a12", "a21", "x1"}, "rrr", value, stdDev, new double[] {}, correlation);
    }

    /** Call van_laar_stability with measured inputs; the value has the bits of the plain call.
     * @param a12 the measured input; a count takes Measured.exact
     * @param a21 the measured input; a count takes Measured.exact
     * @param x1 the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult vanLaarStability(Measured a12, Measured a21, Measured x1) {
        return UncertainSupport.run("van_laar_stability", 1, new String[] {"a12", "a21", "x1"}, "rrr", a12, a21, x1)[0];
    }

    /** Lower-level form of vanLaarStability with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] vanLaarStabilityPropagate(double[] value, double[] stdDev, double[][] correlation) {
        return UncertainSupport.propagate("van_laar_stability", 1, new String[] {"a12", "a21", "x1"}, "rrr", value, stdDev, new double[] {}, correlation);
    }

    /** Call dhll_ln_gamma with measured inputs; the value has the bits of the plain call.
     * @param a the measured input; a count takes Measured.exact
     * @param zPlus the measured input; a count takes Measured.exact
     * @param zMinus the measured input; a count takes Measured.exact
     * @param ionicStrength the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult dhllLnGamma(Measured a, Measured zPlus, Measured zMinus, Measured ionicStrength) {
        return UncertainSupport.run("dhll_ln_gamma", 1, new String[] {"a", "zPlus", "zMinus", "ionicStrength"}, "rccr", a, zPlus, zMinus, ionicStrength)[0];
    }

    /** Lower-level form of dhllLnGamma with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param zPlus the exact count
     * @param zMinus the exact count
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] dhllLnGammaPropagate(double[] value, double[] stdDev, double zPlus, double zMinus, double[][] correlation) {
        return UncertainSupport.propagate("dhll_ln_gamma", 1, new String[] {"a", "zPlus", "zMinus", "ionicStrength"}, "rccr", value, stdDev, new double[] {zPlus, zMinus}, correlation);
    }

    /** Call edh_ln_gamma with measured inputs; the value has the bits of the plain call.
     * @param a the measured input; a count takes Measured.exact
     * @param ba the measured input; a count takes Measured.exact
     * @param zPlus the measured input; a count takes Measured.exact
     * @param zMinus the measured input; a count takes Measured.exact
     * @param ionicStrength the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult edhLnGamma(Measured a, Measured ba, Measured zPlus, Measured zMinus, Measured ionicStrength) {
        return UncertainSupport.run("edh_ln_gamma", 1, new String[] {"a", "ba", "zPlus", "zMinus", "ionicStrength"}, "rrccr", a, ba, zPlus, zMinus, ionicStrength)[0];
    }

    /** Lower-level form of edhLnGamma with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param zPlus the exact count
     * @param zMinus the exact count
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] edhLnGammaPropagate(double[] value, double[] stdDev, double zPlus, double zMinus, double[][] correlation) {
        return UncertainSupport.propagate("edh_ln_gamma", 1, new String[] {"a", "ba", "zPlus", "zMinus", "ionicStrength"}, "rrccr", value, stdDev, new double[] {zPlus, zMinus}, correlation);
    }

    /** Call davies_ln_gamma with measured inputs; the value has the bits of the plain call.
     * @param a the measured input; a count takes Measured.exact
     * @param zPlus the measured input; a count takes Measured.exact
     * @param zMinus the measured input; a count takes Measured.exact
     * @param ionicStrength the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult daviesLnGamma(Measured a, Measured zPlus, Measured zMinus, Measured ionicStrength) {
        return UncertainSupport.run("davies_ln_gamma", 1, new String[] {"a", "zPlus", "zMinus", "ionicStrength"}, "rccr", a, zPlus, zMinus, ionicStrength)[0];
    }

    /** Lower-level form of daviesLnGamma with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param zPlus the exact count
     * @param zMinus the exact count
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] daviesLnGammaPropagate(double[] value, double[] stdDev, double zPlus, double zMinus, double[][] correlation) {
        return UncertainSupport.propagate("davies_ln_gamma", 1, new String[] {"a", "zPlus", "zMinus", "ionicStrength"}, "rccr", value, stdDev, new double[] {zPlus, zMinus}, correlation);
    }

    /** Call pitzer_ln_gamma with measured inputs; the value has the bits of the plain call.
     * @param aPhi the measured input; a count takes Measured.exact
     * @param beta0 the measured input; a count takes Measured.exact
     * @param beta1 the measured input; a count takes Measured.exact
     * @param cPhi the measured input; a count takes Measured.exact
     * @param alpha the measured input; a count takes Measured.exact
     * @param zM the measured input; a count takes Measured.exact
     * @param zX the measured input; a count takes Measured.exact
     * @param nuM the measured input; a count takes Measured.exact
     * @param nuX the measured input; a count takes Measured.exact
     * @param molality the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult pitzerLnGamma(Measured aPhi, Measured beta0, Measured beta1, Measured cPhi, Measured alpha, Measured zM, Measured zX, Measured nuM, Measured nuX, Measured molality) {
        return UncertainSupport.run("pitzer_ln_gamma", 1, new String[] {"aPhi", "beta0", "beta1", "cPhi", "alpha", "zM", "zX", "nuM", "nuX", "molality"}, "rrrrrccccr", aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality)[0];
    }

    /** Lower-level form of pitzerLnGamma with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param zM the exact count
     * @param zX the exact count
     * @param nuM the exact count
     * @param nuX the exact count
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] pitzerLnGammaPropagate(double[] value, double[] stdDev, double zM, double zX, double nuM, double nuX, double[][] correlation) {
        return UncertainSupport.propagate("pitzer_ln_gamma", 1, new String[] {"aPhi", "beta0", "beta1", "cPhi", "alpha", "zM", "zX", "nuM", "nuX", "molality"}, "rrrrrccccr", value, stdDev, new double[] {zM, zX, nuM, nuX}, correlation);
    }

    /** Call pitzer_osmotic_coefficient with measured inputs; the value has the bits of the plain call.
     * @param aPhi the measured input; a count takes Measured.exact
     * @param beta0 the measured input; a count takes Measured.exact
     * @param beta1 the measured input; a count takes Measured.exact
     * @param cPhi the measured input; a count takes Measured.exact
     * @param alpha the measured input; a count takes Measured.exact
     * @param zM the measured input; a count takes Measured.exact
     * @param zX the measured input; a count takes Measured.exact
     * @param nuM the measured input; a count takes Measured.exact
     * @param nuX the measured input; a count takes Measured.exact
     * @param molality the measured input; a count takes Measured.exact
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult pitzerOsmoticCoefficient(Measured aPhi, Measured beta0, Measured beta1, Measured cPhi, Measured alpha, Measured zM, Measured zX, Measured nuM, Measured nuX, Measured molality) {
        return UncertainSupport.run("pitzer_osmotic_coefficient", 1, new String[] {"aPhi", "beta0", "beta1", "cPhi", "alpha", "zM", "zX", "nuM", "nuX", "molality"}, "rrrrrccccr", aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality)[0];
    }

    /** Lower-level form of pitzerOsmoticCoefficient with arrays and a correlation matrix.
     * @param value the nominal values of the real inputs, in the order of the plain function
     * @param stdDev the standard deviations of the real inputs
     * @param zM the exact count
     * @param zX the exact count
     * @param nuM the exact count
     * @param nuX the exact count
     * @param correlation the correlation matrix, or null for the identity
     * @return the result with standard deviation, gradient and warnings
     */
    public static MeasuredResult[] pitzerOsmoticCoefficientPropagate(double[] value, double[] stdDev, double zM, double zX, double nuM, double nuX, double[][] correlation) {
        return UncertainSupport.propagate("pitzer_osmotic_coefficient", 1, new String[] {"aPhi", "beta0", "beta1", "cPhi", "alpha", "zM", "zX", "nuM", "nuX", "molality"}, "rrrrrccccr", value, stdDev, new double[] {zM, zX, nuM, nuX}, correlation);
    }
}
