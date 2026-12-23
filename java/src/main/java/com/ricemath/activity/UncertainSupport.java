// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/** Calls the C functions with the ending _propagate. */
final class UncertainSupport {
    private static final System.Logger LOG = System.getLogger("com.ricemath.activity");

    private UncertainSupport() {}

    /** Overload form: every argument is Measured; mask has r for a real input and c for an exact count. */
    static MeasuredResult[] run(String name, int outs, String[] sig, String mask, Measured... args) {
        int reals = 0;
        for (int i = 0; i < mask.length(); i++) if (mask.charAt(i) == 'r') reals++;
        double[] v = new double[reals];
        double[] s = new double[reals];
        double[] counts = new double[mask.length() - reals];
        int r = 0;
        int c = 0;
        for (int i = 0; i < mask.length(); i++) {
            Measured m = java.util.Objects.requireNonNull(args[i], sig[i]);
            if (mask.charAt(i) == 'r') {
                v[r] = m.value();
                s[r++] = m.stdDev();
            } else {
                if (m.stdDev() != 0.0) {
                    throw new ActivityException(ActivityException.ErrorKind.INVALID_INPUT, sig[i],
                        "an integer count is exact; its std_dev must be 0");
                }
                counts[c++] = m.value();
            }
        }
        return propagate(name, outs, sig, mask, v, s, counts, null);
    }

    private static void checkShape(double[][] corr, int n) {
        if (corr == null) return;
        boolean ok = corr.length == n;
        if (ok) for (double[] row : corr) ok &= row != null && row.length == n;
        if (!ok) {
            throw new ActivityException(ActivityException.ErrorKind.BAD_CORRELATION, "corr",
                "the correlation matrix must be n x n");
        }
    }

    /** Array form with an optional correlation matrix (identity when null). */
    static MeasuredResult[] propagate(String name, int outs, String[] sig, String mask, double[] value,
                                      double[] stdDev, double[] counts, double[][] corr) {
        int n = value.length;
        if (stdDev.length != n) {
            throw new ActivityException(ActivityException.ErrorKind.INVALID_INPUT, "std_dev",
                "std_dev needs one entry for each real input");
        }
        checkShape(corr, n);
        MeasuredResult[] result = new MeasuredResult[outs];
        try (var call = new NativeSupport.Call()) {
            MemorySegment flat = MemorySegment.NULL;
            if (corr != null) {
                double[] f = new double[n * n];
                for (int i = 0; i < n; i++) System.arraycopy(corr[i], 0, f, i * n, n);
                flat = call.array(f);
            }
            var outValue = call.allocate("double", outs);
            var outStd = call.allocate("double", outs);
            var outNote = call.arena.allocate(Math.max(4L, 4L * outs), 4);
            var outGrad = call.allocate("double", (long) outs * n);
            StringBuilder types = new StringBuilder("pp");
            List<Object> args = new ArrayList<>();
            args.add(call.array(value));
            args.add(call.array(stdDev));
            for (double x : counts) {
                types.append('d');
                args.add(x);
            }
            types.append("pppppp");
            args.add(flat);
            args.add(outValue);
            args.add(outStd);
            args.add(outNote);
            args.add(outGrad);
            args.add(call.detail);
            call.invoke(name + "_propagate", types.toString(), args.toArray());
            List<String> all = new ArrayList<>();
            for (int o = 0; o < outs; o++) {
                int note = outNote.get(ValueLayout.JAVA_INT, 4L * o);
                int inputPos = (note >>> 8) - 1;
                String input = inputPos >= 0 && inputPos < sig.length ? sig[inputPos] : "";
                double[] g = new double[n];
                for (int i = 0; i < n; i++) g[i] = outGrad.get(ValueLayout.JAVA_DOUBLE, 8L * (o * n + i));
                if ((note & 255) == 2) {
                    String why = NativeSupport.noteText(note) + (input.isEmpty() ? "" : " (input " + input + ")");
                    result[o] = new MeasuredResult(Double.NaN, Double.NaN, g, List.of(), why);
                } else {
                    List<String> w = new ArrayList<>();
                    if ((note & 255) == 1) {
                        w.add("near_limit: input " + input + " is within 2 standard deviations of its limit");
                    }
                    all.addAll(w);
                    result[o] = new MeasuredResult(outValue.get(ValueLayout.JAVA_DOUBLE, 8L * o),
                        outStd.get(ValueLayout.JAVA_DOUBLE, 8L * o), g, w, null);
                }
            }
            if (!all.isEmpty()) LOG.log(System.Logger.Level.WARNING, name + ": " + String.join("; ", all));
        }
        return result;
    }
}
