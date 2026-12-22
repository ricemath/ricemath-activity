// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;

/** Errors, callbacks, thread isolation, electrolyte precision and the user example. */
public final class BehaviorTest {
    private BehaviorTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void errors() {
        try {
            Activity.margulesGibbsExcess(1.0, 1.0, -0.1);
            throw new AssertionError("Accepted invalid composition");
        } catch (ActivityException error) {
            check(error.kind == ActivityException.ErrorKind.INVALID_INPUT, error.toString());
            check(error.field.equals("x1") && error.position == 2, error.toString());
            check(!error.reason.isEmpty() && error.getMessage().contains("found="), error.toString());
        }
        try {
            var invalid = new Activity.Interaction(2, new double[] {0}, new double[0], new double[0], new double[0]);
            Activity.wilsonLnGamma(invalid, 300, new double[] {0.4, 0.6});
            throw new AssertionError("Accepted invalid coefficient length");
        } catch (ActivityException error) {
            check(error.field.equals("a") && error.position == 0, error.toString());
            check(error.set == 0 && error.expected == 0 && error.found == 0 && error.index == 0 &&
                error.expectedValue == 0 && error.foundValue == 0, "Absent numeric fields were not cleared");
        }
        check(Activity.margulesGibbsExcess(1.0, 1.0, 0.5) == 0.25, "Call after error failed");
    }

    private static void callbacks() {
        var failure = new IllegalArgumentException("callback failure");
        int[] calls = {0};
        try {
            Activity.dewPressure(new double[] {20, 10}, new double[] {0.4, 0.6}, (x, out) -> {
                calls[0]++;
                throw failure;
            });
            throw new AssertionError("Callback exception lost");
        } catch (IllegalArgumentException error) {
            check(error == failure && calls[0] == 1, "Exception identity or callback stop");
        }
        var fatal = new AssertionError("float callback failure");
        try {
            Activity.bubblePressure(new float[] {20, 10}, new float[] {0.5f, 0.5f}, (x, out) -> { throw fatal; });
            throw new AssertionError("Callback error lost");
        } catch (AssertionError error) {
            check(error == fatal, "Callback Error identity");
        }
        var bubble = Activity.bubblePressure(new double[] {20, 10}, new double[] {0.5, 0.5},
            (x, out) -> Arrays.fill(out, 0));
        check(bubble.pressure() == 15 && Math.abs(bubble.fractions()[0] - 2.0 / 3) < 1e-15, "Ideal bubble");
        var dew = Activity.dewPressure(new double[] {20, 10}, bubble.fractions(),
            (x, out) -> Arrays.fill(out, 0));
        check(Math.abs(dew.pressure() - 15) < 1e-12 && Math.abs(dew.fractions()[0] - 0.5) < 1e-12, "Ideal dew");
        var bubble32 = Activity.bubblePressure(new float[] {20, 10}, new float[] {0.5f, 0.5f},
            (x, out) -> Arrays.fill(out, 0));
        var dew32 = Activity.dewPressure(new float[] {20, 10}, bubble32.fractions(),
            (x, out) -> Arrays.fill(out, 0));
        check(bubble32.pressure() == 15 && Math.abs(dew32.pressure() - 15) < 1e-4, "Float phase pressures");
        var nested = Activity.bubblePressure(new double[] {20, 10}, new double[] {0.5, 0.5},
            (x, out) -> System.arraycopy(Activity.margulesLnGamma(0, 0, x[0]), 0, out, 0, out.length));
        check(nested.pressure() == 15, "Nested native callback");
    }

    private static void threads() throws Exception {
        var start = new CyclicBarrier(4);
        var jobs = new ArrayList<Callable<Boolean>>();
        for (int worker = 0; worker < 4; worker++) {
            jobs.add(() -> {
                start.await(5, TimeUnit.SECONDS);
                var table = new Activity.Interaction(2, new double[0], new double[0], new double[0], new double[0]);
                for (int i = 0; i < 50; i++) {
                    check(Arrays.equals(Activity.wilsonLnGamma(table, 300, new double[] {0.4, 0.6}), new double[2]),
                        "Concurrent ideal Wilson");
                    errors();
                    callbacks();
                }
                return true;
            });
        }
        try (var pool = Executors.newFixedThreadPool(4)) {
            for (var future : pool.invokeAll(jobs, 30, TimeUnit.SECONDS)) check(future.get(), "Worker failed");
        }
    }

    private static void electrolyte() throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/electrolyte.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] fields = line.split("\t");
            var input = new ArrayList<Float>();
            for (String number : fields[1].split(",")) input.add(Float.valueOf(number));
            if (fields[0].startsWith("pitzer")) input.remove(5);
            var words = fields[0].split("_");
            var name = new StringBuilder(words[0]);
            for (int i = 1; i < words.length; i++) name.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
            Class<?>[] types = new Class<?>[input.size()];
            Arrays.fill(types, float.class);
            float got = (float) Activity.class.getMethod(name.toString(), types).invoke(null, input.toArray());
            double want = Double.parseDouble(fields[2]);
            check(Math.abs(got - want) <= 32 * Math.ulp(1.0f) * Math.max(1, Math.abs(want)), "Electrolyte f32 " + line);
            count++;
        }
        check(count > 10, "Empty electrolyte data");
    }

    private static void example() throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        String source = page.split("```java\\n", 2)[1].split("```", 2)[0];
        Path path = Path.of("target/java/Example.java");
        Files.writeString(path, source);
        var compile = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "javac").toString(),
            "--release", "22", "-Xlint:all", "-Werror", "-cp", "target/java/classes", "-d", "target/java/classes", path.toString())
            .inheritIO().start();
        check(compile.waitFor(15, TimeUnit.SECONDS) && compile.exitValue() == 0, "Example compile");
        var run = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Dricemath.activity.lib=" + System.getProperty("ricemath.activity.lib"),
            "-cp", "target/java/classes", "Example").redirectErrorStream(true).start();
        check(run.waitFor(15, TimeUnit.SECONDS) && run.exitValue() == 0, "Example run");
        String output = new String(run.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        String wanted = page.split("```text\\n", 2)[1].split("```", 2)[0];
        check(output.replace("\r\n", "\n").equals(wanted), "Example output differs: " + output);
    }

    private static double[] numbers(String text) {
        if (text.equals("-")) return new double[0];
        return Arrays.stream(text.split(",")).mapToDouble(v -> Double.parseDouble(v.replace("nan", "NaN").replace("inf", "Infinity"))).toArray();
    }

    private static Object vector(double[] v, boolean single) {
        if (!single) return v;
        float[] result = new float[v.length];
        for (int i = 0; i < v.length; i++) result[i] = (float) v[i];
        return result;
    }

    private static void derivatives() throws Exception {
        var cases = new java.util.HashMap<String, java.util.Map<String, double[]>>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/cases.tsv"))) {
            if (line.startsWith("#") || line.startsWith("case")) continue;
            String[] row = line.split("\t");
            cases.computeIfAbsent(row[0], k -> new java.util.HashMap<>()).put(row[1], numbers(row[2]));
        }
        var seen = new java.util.HashSet<String>();
        for (String file : List.of("derivatives_t", "derivatives_n")) {
            for (String line : Files.readAllLines(Path.of("tests/data/" + file + ".tsv"))) {
                if (line.startsWith("#") || line.startsWith("function")) continue;
                String[] row = line.split("\t");
                var c = cases.get(row[1]);
                String[] words = row[0].split("_");
                var methodName = new StringBuilder(words[0]);
                for (int i = 1; i < words.length; i++) methodName.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
                for (boolean single : new boolean[] {false, true}) {
                    Class<?> scalar = single ? float.class : double.class;
                    Class<?> array = single ? float[].class : double[].class;
                    String suffix = single ? "F32" : "";
                    Class<?> interaction = Class.forName("com.ricemath.activity.Activity$Interaction" + suffix);
                    Object table = interaction.getConstructors()[0].newInstance((long) c.get("n")[0],
                        vector(c.getOrDefault("a", new double[0]), single), vector(c.getOrDefault("b", new double[0]), single),
                        vector(c.getOrDefault("e", new double[0]), single), vector(c.getOrDefault("f", new double[0]), single));
                    Object model = table;
                    if (words[0].equals("nrtl")) model = Class.forName("com.ricemath.activity.Activity$Nrtl" + suffix).getConstructors()[0]
                        .newInstance(table, vector(c.get("alpha"), single));
                    if (words[0].equals("uniquac")) model = Class.forName("com.ricemath.activity.Activity$Uniquac" + suffix).getConstructors()[0]
                        .newInstance(table, vector(c.get("r"), single), vector(c.get("q"), single));
                    var types = new ArrayList<Class<?>>(List.of(model.getClass(), scalar, array));
                    var args = new ArrayList<Object>();
                    args.add(model);
                    if (single) args.add(Float.valueOf(row[2])); else args.add(Double.valueOf(row[2]));
                    args.add(vector(numbers(row[3]), single));
                    if (words[0].equals("nrtl")) {
                        types.add(array);
                        args.add(vector(Arrays.stream(c.get("alpha")).map(v -> v / 1024).toArray(), single));
                    }
                    var method = Activity.class.getMethod(methodName.toString(), types.toArray(Class<?>[]::new));
                    Object result = method.invoke(null, args.toArray());
                    double[] got;
                    if (result instanceof double[] v) got = v;
                    else if (result instanceof float[] v) { got = new double[v.length]; for (int i = 0; i < v.length; i++) got[i] = v[i]; }
                    else got = new double[] {((Number) result).doubleValue()};
                    double[] want = numbers(row[4]);
                    double bound = Double.parseDouble(row[5]) * Double.parseDouble(row[6]) * (single ? Math.ulp(1f) : Math.ulp(1d));
                    check(got.length == want.length, "Derivative result length");
                    for (int i = 0; i < got.length; i++) check(Math.abs(got[i] - want[i]) <= bound, line);
                    if (single) args.set(1, Float.valueOf(0)); else args.set(1, Double.valueOf(0));
                    try { method.invoke(null, args.toArray()); throw new AssertionError("Accepted zero temperature"); }
                    catch (java.lang.reflect.InvocationTargetException error) {
                        check(error.getCause() instanceof ActivityException e && e.kind == ActivityException.ErrorKind.INVALID_INPUT && e.field.equals("t"), error.toString());
                    }
                }
                seen.add(row[0]);
            }
        }
        var ideal = new Activity.Interaction(1, new double[0], new double[0], new double[0], new double[0]);
        var idealNrtl = new Activity.Nrtl(ideal, new double[] {0});
        var idealUniquac = new Activity.Uniquac(ideal, new double[] {1}, new double[] {1});
        check(Activity.wilsonLnGammaDt(ideal, 320.0, new double[] {1})[0] == 0.0, "Ideal wilsonLnGammaDt page example");
        check(Activity.wilsonExcessEnthalpy(ideal, 320.0, new double[] {1}) == 0.0, "Ideal wilsonExcessEnthalpy page example");
        check(Activity.nrtlLnGammaDt(idealNrtl, 320.0, new double[] {1}, new double[] {0})[0] == 0.0, "Ideal nrtlLnGammaDt page example");
        check(Activity.nrtlExcessEnthalpy(idealNrtl, 320.0, new double[] {1}, new double[] {0}) == 0.0, "Ideal nrtlExcessEnthalpy page example");
        check(Activity.uniquacLnGammaDt(idealUniquac, 320.0, new double[] {1})[0] == 0.0, "Ideal uniquacLnGammaDt page example");
        check(Activity.uniquacExcessEnthalpy(idealUniquac, 320.0, new double[] {1}) == 0.0, "Ideal uniquacExcessEnthalpy page example");
        check(Activity.wilsonLnGammaDn(ideal, 320.0, new double[] {1})[0] == 0.0, "Ideal wilsonLnGammaDn page example");
        check(seen.size() == 7, "Seven derivative functions");
        System.out.println("BehaviorTest: seven derivatives, both precisions, independent references and errors PASS");
    }

    /** Given invalid inputs and concurrent callbacks, when called, then errors stay in Java.
     * @param args unused
     * @throws Exception on a failed test
     */
    public static void main(String[] args) throws Exception {
        derivatives(); errors(); callbacks(); threads(); electrolyte(); example();
        check(!Activity.version().isBlank(), "Version");
        check(Activity.errorKindName(ActivityException.ErrorKind.INVALID_INPUT).equals("invalid_input"), "Kind name");
        check(Activity.errorKind(769) == ActivityException.ErrorKind.INVALID_INPUT, "Kind decode");
        System.out.println("BehaviorTest: errors, callbacks, four threads, f32 electrolytes and page example PASS");
    }
}
