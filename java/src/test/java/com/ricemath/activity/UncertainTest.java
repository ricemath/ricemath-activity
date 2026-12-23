// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Tests the Measured overloads: no ambiguity, the reference table, errors and warnings. */
public final class UncertainTest {
    private UncertainTest() {}

    private static final String[][] COUNT_MASK = {
        {"dhllLnGamma", "rccr"}, {"daviesLnGamma", "rccr"}, {"edhLnGamma", "rrccr"},
        {"pitzerLnGamma", "rrrrrccccr"}, {"pitzerOsmoticCoefficient", "rrrrrccccr"}
    };

    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }

    private static boolean near(double a, double b) {
        return Math.abs(a - b) <= 1e-11 * Math.max(1.0, Math.abs(b));
    }

    private static String camel(String s) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char c : s.toCharArray()) {
            if (c == '_') up = true;
            else { b.append(up ? Character.toUpperCase(c) : c); up = false; }
        }
        return b.toString();
    }

    private static String maskOf(String name) {
        for (String[] m : COUNT_MASK) if (m[0].equals(name)) return m[1];
        return "rrr";
    }

    private static double[] nums(String s) {
        if (s.isEmpty()) return new double[0];
        String[] p = s.split(",");
        double[] r = new double[p.length];
        for (int i = 0; i < p.length; i++) r[i] = Double.parseDouble(p[i]);
        return r;
    }

    private static Method find(String name, Class<?> type, int count) throws Exception {
        for (Method m : Activity.class.getMethods()) {
            if (!m.getName().equals(name) || m.getParameterCount() != count) continue;
            boolean all = true;
            for (Class<?> c : m.getParameterTypes()) all &= c == type;
            if (all) return m;
        }
        throw new AssertionError("no method " + name);
    }

    private static void plainCompiles() {
        // Compile-time proof: plain double and float calls need no cast and are not ambiguous.
        double[] d = Activity.margulesLnGamma(1.3, 0.7, 0.35);
        float[] f = Activity.margulesLnGamma(1.3f, 0.7f, 0.35f);
        double p = Activity.pitzerLnGamma(0.39, 0.0765, 0.2664, 0.00127, 2.0, 1, 1, 1, 1, 0.5);
        float q = Activity.dhllLnGamma(1.17f, 1f, 1f, 0.3f);
        double e = Activity.edhLnGamma(1.17, 1.5, 1, 1, 0.3);
        check(d.length == 2 && f.length == 2 && !Double.isNaN(p) && !Float.isNaN(q) && !Double.isNaN(e), "plain");
    }

    private static void replay(Path table) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(table)) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] c = line.split("\t", -1);
            String name = camel(c[0]);
            int output = Integer.parseInt(c[1]);
            double[] ints = nums(c[2]);
            double[] reals = nums(c[3]);
            double value = Double.parseDouble(c[4]);
            double[] grad = nums(c[5]);
            String mask = maskOf(name);
            Object[] plain = new Object[mask.length()];
            Object[] meas = new Object[mask.length()];
            double[] exactStd = new double[reals.length];
            double[] std = new double[reals.length];
            double[] counts = ints;
            int r = 0;
            int k = 0;
            for (int i = 0; i < mask.length(); i++) {
                double x = mask.charAt(i) == 'r' ? reals[r++] : ints[k++];
                plain[i] = x;
                boolean real = mask.charAt(i) == 'r';
                meas[i] = real ? new Measured(x, 0.01) : Measured.exact(x);
            }
            Method pm = find(name, double.class, mask.length());
            Method um = find(name, Measured.class, mask.length());
            Object pr = pm.invoke(null, plain);
            double plainValue = pr instanceof double[] a ? a[output] : (Double) pr;
            check(Double.doubleToLongBits(plainValue) == Double.doubleToLongBits(
                value(um.invoke(null, meas), output)), name + ": value bits differ from the plain call");
            check(near(plainValue, value), name + ": plain value differs from the table");
            Object ur = um.invoke(null, meas);
            MeasuredResult res = ur instanceof MeasuredResult[] a ? a[output] : (MeasuredResult) ur;
            check(res.isAvailable() && res.warnings().isEmpty(), name + ": unexpected warning");
            double var = 0;
            check(res.gradient().length == grad.length, name + ": gradient length");
            for (int i = 0; i < grad.length; i++) {
                check(near(res.gradient()[i], grad[i]), name + ": gradient " + i);
                var += grad[i] * grad[i] * 1e-4;
            }
            check(Math.abs(res.stdDev() - Math.sqrt(var)) <= 1e-11 * Math.max(1.0, Math.sqrt(var)), name + ": stdDev");
            // exact inputs give std_dev 0
            Object[] ex = new Object[meas.length];
            for (int i = 0; i < ex.length; i++) ex[i] = Measured.exact((Double) plain[i]);
            Object er = um.invoke(null, ex);
            MeasuredResult eres = er instanceof MeasuredResult[] a ? a[output] : (MeasuredResult) er;
            check(eres.stdDev() == 0.0, name + ": exact inputs give std_dev 0");
            rows++;
        }
        check(rows == 38, "rows replayed: " + rows);
    }

    private static double value(Object r, int output) {
        return r instanceof MeasuredResult[] a ? a[output].value() : ((MeasuredResult) r).value();
    }

    private static void errors() {
        for (double bad : new double[] {-1.0, Double.NaN, Double.POSITIVE_INFINITY}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("bad std_dev accepted");
            } catch (ActivityException ex) {
                check(ex.kind == ActivityException.ErrorKind.BAD_STD_DEV && ex.getMessage().contains("std_dev"),
                    "std_dev error names std_dev");
            }
        }
        // a nominal value outside the range is an error, as in the plain call
        try {
            Activity.margulesGibbsExcess(new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(1.5, 0.01));
            throw new AssertionError("x1 > 1 accepted");
        } catch (ActivityException ex) {
            check(ex.kind == ActivityException.ErrorKind.INVALID_INPUT, "invalid input kind");
        }
        // an inexact count is rejected with the input name
        try {
            Activity.dhllLnGamma(Measured.exact(1.17), new Measured(1, 0.1), Measured.exact(1), Measured.exact(0.3));
            throw new AssertionError("inexact count accepted");
        } catch (ActivityException ex) {
            check(ex.field.equals("zPlus"), "count error names the input");
        }
        // a bad correlation matrix
        try {
            Activity.margulesGibbsExcessPropagate(new double[] {1.3, 0.7, 0.35}, new double[] {0.01, 0.01, 0.01},
                new double[][] {{1, 0}, {0, 1}});
            throw new AssertionError("bad matrix accepted");
        } catch (ActivityException ex) {
            check(ex.kind == ActivityException.ErrorKind.BAD_CORRELATION, "bad correlation kind");
        }
    }

    private static void nearLimit() {
        // x1 = 0.01 with std_dev 0.01 reaches below 0: the result comes with a near_limit warning
        MeasuredResult r = Activity.margulesGibbsExcess(new Measured(1.3, 0.01), new Measured(0.7, 0.01),
            new Measured(0.01, 0.01));
        check(r.isAvailable() && r.warnings().size() == 1 && r.warnings().get(0).contains("x1")
            && r.toString().contains("near_limit"), "near_limit warning names x1");
        check(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(Activity.margulesGibbsExcess(1.3, 0.7, 0.01)), "value bits");
    }

    private static void correlation() {
        double[] v = {1.3, 0.7, 0.35};
        double[] s = {0.01, 0.02, 0.01};
        MeasuredResult id = Activity.margulesGibbsExcessPropagate(v, s, null)[0];
        MeasuredResult same = Activity.margulesGibbsExcessPropagate(v, s,
            new double[][] {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}})[0];
        check(id.stdDev() == same.stdDev(), "identity matrix equals none");
        double[] g = id.gradient();
        MeasuredResult lin = Activity.margulesGibbsExcessPropagate(v, s,
            new double[][] {{1, 0.5, 0}, {0.5, 1, 0}, {0, 0, 1}})[0];
        double var = 0;
        double[][] rm = {{1, 0.5, 0}, {0.5, 1, 0}, {0, 0, 1}};
        for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++) var += g[i] * g[j] * s[i] * s[j] * rm[i][j];
        check(near(lin.stdDev(), Math.sqrt(var)), "correlated variance");
    }

    /** Run the tests.
     * @param args ignored; the table is tests/data/uncertain_reference.tsv
     * @throws Exception on a failure
     */
    public static void main(String[] args) throws Exception {
        plainCompiles();
        replay(Path.of("tests/data/uncertain_reference.tsv"));
        errors();
        nearLimit();
        correlation();
        System.out.println("UncertainTest ok");
    }
}
