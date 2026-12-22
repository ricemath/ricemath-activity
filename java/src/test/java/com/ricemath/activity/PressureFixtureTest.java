// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;

/** Replays successful pressure oracle rows with synchronous Wilson callbacks. */
public final class PressureFixtureTest {
    private PressureFixtureTest() {}

    private static double[] numbers(String text) {
        return text.equals("-") ? new double[0] : Arrays.stream(text.split(",")).mapToDouble(s -> switch (s) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        }).toArray();
    }

    private static float[] floats(double[] values) {
        float[] out = new float[values.length];
        for (int i = 0; i < out.length; i++) out[i] = (float) values[i];
        return out;
    }

    private static double[] calculate(String[] row, Map<String, double[]> model, boolean single) {
        double[] empty = new double[0];
        double[] a = model.getOrDefault("a", empty), b = model.getOrDefault("b", empty);
        double[] e = model.getOrDefault("e", empty), f = model.getOrDefault("f", empty);
        long n = (long) model.get("n")[0];
        double temperature = Double.parseDouble(row[2]);
        double[] input = numbers(row[3]), psat = model.get("psat");
        boolean dew = row[0].equals("dew_pressure");
        if (single) {
            var table = new Activity.InteractionF32(n, floats(a), floats(b), floats(e), floats(f));
            Activity.ActivityCallbackF32 callback = (x, out) ->
                System.arraycopy(Activity.wilsonLnGamma(table, (float) temperature, x), 0, out, 0, out.length);
            var pressure = dew ? Activity.dewPressure(floats(psat), floats(input), callback) :
                Activity.bubblePressure(floats(psat), floats(input), callback);
            double[] result = new double[pressure.fractions().length + 1];
            result[0] = pressure.pressure();
            for (int i = 1; i < result.length; i++) result[i] = pressure.fractions()[i - 1];
            return result;
        }
        var table = new Activity.Interaction(n, a, b, e, f);
        Activity.ActivityCallback callback = (x, out) ->
            System.arraycopy(Activity.wilsonLnGamma(table, temperature, x), 0, out, 0, out.length);
        var pressure = dew ? Activity.dewPressure(psat, input, callback) : Activity.bubblePressure(psat, input, callback);
        double[] result = new double[pressure.fractions().length + 1];
        result[0] = pressure.pressure();
        System.arraycopy(pressure.fractions(), 0, result, 1, result.length - 1);
        return result;
    }

    /** Given pressure oracle values, when callbacks run, then both widths meet each row's tolerance.
     * @param args unused
     * @throws Exception on unreadable data or a mismatch
     */
    public static void main(String[] args) throws Exception {
        var cases = new HashMap<String, Map<String, double[]>>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/cases.tsv"))) {
            if (line.startsWith("#") || line.startsWith("case")) continue;
            String[] row = line.split("\t");
            cases.computeIfAbsent(row[0], k -> new HashMap<>()).put(row[1], numbers(row[2]));
        }
        int count = 0;
        for (boolean single : new boolean[] {false, true}) {
            var cache = new HashMap<String, double[]>();
            Path path = Path.of("tests/fixtures/" + (single ? "values_f32.tsv" : "values.tsv"));
            for (String line : Files.readAllLines(path)) {
                if (!line.startsWith("bubble_pressure\t") && !line.startsWith("dew_pressure\t")) continue;
                String[] row = line.split("\t");
                if (!row[5].equals("-")) continue;
                String key = String.join("\t", Arrays.copyOfRange(row, 0, 4));
                double[] result = cache.computeIfAbsent(key, k -> calculate(row, cases.get(row[1]), single));
                double got = result[Integer.parseInt(row[4])], want = Double.parseDouble(row[6]);
                double bound = Double.parseDouble(row[8]) * (single ? Math.ulp(1.0f) : Math.ulp(1.0)) * Double.parseDouble(row[7]);
                if (!Double.isFinite(got) || Math.abs(got - want) > bound) {
                    throw new AssertionError(path + ": " + line + " got=" + got + " bound=" + bound);
                }
                count++;
            }
        }
        if (count < 400) throw new AssertionError("Incomplete pressure data: " + count);
        System.out.println("PressureFixtureTest: " + count + " oracle values at recorded tolerances PASS");
    }
}
