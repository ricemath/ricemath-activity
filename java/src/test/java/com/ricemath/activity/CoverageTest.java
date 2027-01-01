// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.regex.Pattern;

/** Header coverage and user page contract. */
public final class CoverageTest {
    private CoverageTest() {}

    /** Given the header, when inspected, then every export has a typed method and documentation.
     * @param args unused
     * @throws Exception if a file cannot be read or an export is missing
     */
    public static void main(String[] args) throws Exception {
        var header = Files.readString(Path.of("capi/include/ricemath_activity.h"));
        var page = Files.readString(Path.of("java/README.md"));
        var exports = Pattern.compile("(?:int32_t |const char \\*)rm_activity_(\\w+)\\(").matcher(header);
        int count = 0;
        while (exports.find()) {
            if (exports.group(1).endsWith("_ratio") || exports.group(1).endsWith("_i64")) {
                if (!Files.readString(Path.of("docs/language-coverage.md")).contains(
                    "| java | *_" + (exports.group(1).endsWith("_ratio") ? "ratio" : "i64") + " |")) {
                    throw new AssertionError("No reason for " + exports.group(1));
                }
                count++;
                continue;
            }
            String name = exports.group(1).replaceFirst("_f32$", "");
            var words = name.split("_");
            var camel = new StringBuilder(words[0]);
            for (int i = 1; i < words.length; i++) {
                camel.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
            }
            String method = camel.toString();
            boolean present = Arrays.stream(Activity.class.getMethods()).anyMatch(m ->
                m.getName().equals(method) && (!exports.group(1).endsWith("_f32") ||
                    Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float.class || t == float[].class || t.getSimpleName().endsWith("F32"))));
            if (!present || !page.contains("`" + method + "`")) {
                throw new AssertionError("Missing export or page entry: " + exports.group(1));
            }
            count++;
        }
        if (count < 60 || !page.contains("```java") || !page.contains("```text") ||
            !page.contains("catch (ActivityException") || !page.contains("<!-- user-page -->")) {
            throw new AssertionError("Incomplete header or page");
        }
        System.out.println("CoverageTest: " + count + " exports and user page PASS");
    }
}
