// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Replays the repository's independently checked reference calls. */
public final class ReplayTest {
    private ReplayTest() {}
    private static final String[] NAMES = {
        "margulesLnGamma", "margulesGibbsExcess", "vanLaarLnGamma", "vanLaarGibbsExcess",
        "wilsonLnGamma", "wilsonGibbsExcess", "nrtlLnGamma", "nrtlGibbsExcess",
        "uniquacLnGamma", "uniquacGibbsExcess", "regularLnGamma", "regularGibbsExcess",
        "regularFloryHugginsLnGamma", "regularFloryHugginsGibbsExcess", "unifacLnGamma",
        "unifacGibbsExcess", "unifacDortmundLnGamma", "unifacDortmundGibbsExcess",
        "unifacWorkLen", "margulesLnGammaDx", "margulesStability", "vanLaarLnGammaDx",
        "vanLaarStability", "nrtlLnGammaDn", "regularLnGammaDn", "regularFloryHugginsLnGammaDn",
        "uniquacLnGammaDn", "bubblePressure", "dewPressure", "dhllLnGamma", "edhLnGamma",
        "daviesLnGamma", "pitzerLnGamma", "pitzerOsmoticCoefficient"
    };

    private static final class Cursor {
        final double[] values;
        final boolean single;
        int position;
        Cursor(String text, boolean single) {
            values = decode(text);
            this.single = single;
        }
        double next() { return values[position++]; }
        Object scalar() {
            if (single) return Float.valueOf((float) next());
            return Double.valueOf(next());
        }
        Object vector(double[] values) {
            if (!single) return values;
            float[] result = new float[values.length];
            for (int i = 0; i < values.length; i++) result[i] = (float) values[i];
            return result;
        }
        double[] rawArray() {
            int length = (int) next();
            double[] out = Arrays.copyOfRange(values, position, position + length);
            position += length;
            return out;
        }
        Object array() { return vector(rawArray()); }
        Object rest() {
            double[] result = Arrays.copyOfRange(values, position, values.length);
            position = values.length;
            return vector(result);
        }
        Object record(String name, Object... args) throws ReflectiveOperationException {
            Class<?> type = Class.forName("com.ricemath.activity.Activity$" + name + (single ? "F32" : ""));
            return type.getConstructors()[0].newInstance(args);
        }
        Object interaction() throws ReflectiveOperationException {
            return record("Interaction", (long) next(), array(), array(), array(), array());
        }
        Object model(int number) throws ReflectiveOperationException {
            if (number >= 14 && number <= 17) {
                long n = (long) next(), m = (long) next();
                Object r = array(), q = array();
                long[] main = Arrays.stream(rawArray()).mapToLong(v -> (long) v).toArray();
                Object groups = record("Groups", n, m, r, q, main, array());
                return record("Unifac", groups, interaction());
            }
            if ((number >= 10 && number <= 13) || number == 24 || number == 25) {
                return record("Regular", array(), array());
            }
            if (number == 8 || number == 9 || number == 26) {
                Object r = array(), q = array();
                return record("Uniquac", interaction(), r, q);
            }
            Object table = interaction();
            if (number == 6 || number == 7 || number == 23) return record("Nrtl", table, array());
            return table;
        }
    }

    static double[] decode(String text) {
        if (text.equals("-")) return new double[0];
        return Arrays.stream(text.split(",")).mapToDouble(s ->
            Double.longBitsToDouble(Long.parseUnsignedLong(s, 16))).toArray();
    }

    private static Object[] arguments(int number, Cursor c) throws ReflectiveOperationException {
        var args = new ArrayList<Object>();
        if (number == 18) {
            args.add((long) c.next()); args.add((long) c.next());
        } else if (number <= 3 || (number >= 19 && number <= 22) || number >= 29) {
            while (c.position < c.values.length) args.add(c.scalar());
        } else if (number == 27 || number == 28) {
            args.add(c.array()); args.add(c.array());
            if (c.next() != 0) throw new AssertionError("Unknown callback slot");
            if (c.single) {
                args.add((Activity.ActivityCallbackF32) (x, out) -> Arrays.fill(out, Float.NaN));
            } else {
                args.add((Activity.ActivityCallback) (x, out) -> Arrays.fill(out, Double.NaN));
            }
        } else {
            args.add(c.model(number)); args.add(c.scalar()); args.add(c.rest());
        }
        if (c.position != c.values.length) throw new AssertionError("Unused input slots");
        return args.toArray();
    }

    private static Method method(String name, Object[] args) {
        return Arrays.stream(Activity.class.getMethods()).filter(m -> {
            if (!m.getName().equals(name) || m.getParameterCount() != args.length) return false;
            Class<?>[] types = m.getParameterTypes();
            for (int i = 0; i < types.length; i++) {
                Class<?> type = types[i];
                if (type == float.class) type = Float.class;
                if (type == double.class) type = Double.class;
                if (type == long.class) type = Long.class;
                if (!type.isInstance(args[i])) return false;
            }
            return true;
        }).findFirst().orElseThrow(() -> new AssertionError("No overload for " + name));
    }

    private static double[] result(Object value) {
        if (value instanceof Number number) return new double[] {number.doubleValue()};
        if (value instanceof double[] array) return array;
        if (value instanceof float[] array) {
            double[] result = new double[array.length];
            for (int i = 0; i < array.length; i++) result[i] = array[i];
            return result;
        }
        double pressure;
        double[] fractions;
        if (value instanceof Activity.Pressure p) {
            pressure = p.pressure(); fractions = p.fractions();
        } else if (value instanceof Activity.PressureF32 p) {
            pressure = p.pressure(); fractions = result(p.fractions());
        } else throw new AssertionError("Unknown output type");
        double[] result = new double[fractions.length + 1];
        result[0] = pressure;
        System.arraycopy(fractions, 0, result, 1, fractions.length);
        return result;
    }

    /** Given reference calls, when replayed, then all result bits and error fields agree.
     * @param args path to the native reference call stream
     * @throws Exception on invalid reference data or a failed call
     */
    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of(args[0]));
        Set<String> covered = new HashSet<>();
        int count = 0;
        for (String line : lines) {
            if (line.startsWith("END ")) continue;
            String[] row = line.split("\t");
            if (row.length != 8 || !row[0].equals("R")) throw new AssertionError("Bad reference row");
            boolean single = row[1].equals("f32");
            int number = Integer.parseInt(row[2]), wanted = Integer.parseInt(row[6]);
            var cursor = new Cursor(row[4], single);
            Object[] input = arguments(number, cursor);
            Method method = method(NAMES[number], input);
            try {
                double[] got = result(method.invoke(null, input));
                double[] expected = decode(row[5]);
                if (wanted != 0 || got.length != expected.length) throw new AssertionError("Status or shape");
                for (int i = 0; i < got.length; i++) {
                    if (Double.doubleToLongBits(got[i]) != Double.doubleToLongBits(expected[i])) {
                        throw new AssertionError(NAMES[number] + " " + row[1] + " case " + row[3] +
                            " index " + i + ": " + got[i] + " != " + expected[i]);
                    }
                }
            } catch (InvocationTargetException ex) {
                if (!(ex.getCause() instanceof ActivityException error)) throw ex;
                String field = error.field.isEmpty() ? "-" : error.field;
                if (error.kind.ordinal() != wanted || !field.equals(row[7])) {
                    throw new AssertionError(NAMES[number] + " case " + row[3] + ": " + error, error);
                }
            }
            covered.add(row[1] + ":" + number);
            count++;
        }
        if (!lines.getLast().equals("END " + count)) throw new AssertionError("Reference count");
        for (int i = 0; i < NAMES.length; i++) {
            if (!covered.contains("f64:" + i) || (i < 29 && !covered.contains("f32:" + i))) {
                throw new AssertionError("Uncovered reference function " + NAMES[i]);
            }
        }
        System.out.println("ReplayTest: " + count + " calls match native reference bits and errors PASS");
    }
}
