// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

// FFM restricted operations stay inside this audited native boundary.
@SuppressWarnings("restricted")
final class NativeSupport {
    static final ValueLayout.OfLong SIZE = ValueLayout.JAVA_LONG;
    static final java.lang.foreign.AddressLayout ADDRESS = ValueLayout.ADDRESS;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();

    private NativeSupport() {}


    private static SymbolLookup load() {
        if (ADDRESS.byteSize() != 8 || LINKER.canonicalLayouts().get("size_t").byteSize() != 8) {
            throw new UnsatisfiedLinkError("ricemath.activity requires a 64-bit native ABI");
        }
        String file = System.mapLibraryName("ricemath_activity_capi");
        var errors = new StringBuilder();
        String[] paths = {System.getProperty("ricemath.activity.lib"), System.getenv("RICEMATH_ACTIVITY_LIB")};
        for (String path : paths) {
            if (path == null || path.isBlank()) continue;
            try {
                System.load(Path.of(path).toAbsolutePath().toString());
                return SymbolLookup.loaderLookup();
            } catch (UnsatisfiedLinkError | RuntimeException ex) {
                errors.append("\n").append(path).append(": ").append(ex.getMessage());
            }
        }
        String platform = platform();
        String entry = "/native/" + platform + "/" + file;
        try (var resource = NativeSupport.class.getResourceAsStream(entry)) {
            if (resource != null) {
                Path folder = Files.createTempDirectory("ricemath-activity-");
                Path copy = folder.resolve(file);
                // deleteOnExit runs in reverse order: the file goes first, then its folder.
                folder.toFile().deleteOnExit();
                copy.toFile().deleteOnExit();
                Files.copy(resource, copy, StandardCopyOption.REPLACE_EXISTING);
                System.load(copy.toAbsolutePath().toString());
                return SymbolLookup.loaderLookup();
            }
            errors.append("\njar: holds no ").append(entry.substring(1)).append(" for platform ").append(platform);
        } catch (IOException | UnsatisfiedLinkError | RuntimeException ex) {
            errors.append("\njar: ").append(ex.getMessage());
        }
        try {
            System.loadLibrary("ricemath_activity_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError ex) {
            var failure = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + platform +
                "; set -Dricemath.activity.lib=/path/" + file +
                " or RICEMATH_ACTIVITY_LIB, or provide the library in the jar or java.library.path" + errors);
            failure.initCause(ex);
            throw failure;
        }
    }

    static String platform() {
        String os = System.getProperty("os.name", "unknown").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch", "unknown").toLowerCase(java.util.Locale.ROOT);
        String name = os.startsWith("linux") ? "linux" : os.startsWith("mac") || os.startsWith("darwin") ? "macos"
            : os.startsWith("windows") ? "windows" : os.replaceAll("[^a-z0-9]+", "_");
        String cpu = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
            : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch.replaceAll("[^a-z0-9_]+", "_");
        return name + "-" + cpu;
    }

    private static MemorySegment symbol(String name) {
        return LIBRARY.find("rm_activity_" + name).orElseThrow(() ->
            new UnsatisfiedLinkError("Missing C export rm_activity_" + name));
    }

    static String version() {
        return text("version", FunctionDescriptor.of(ADDRESS));
    }

    static int kindCode(int code) {
        try {
            return (int) LINKER.downcallHandle(symbol("error_kind"),
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT)).invokeExact(code);
        } catch (Throwable ex) {
            throw propagate(ex);
        }
    }

    static String kindName(int kind) {
        return text("error_kind_name", FunctionDescriptor.of(ADDRESS, ValueLayout.JAVA_INT), kind);
    }

    static String noteText(int note) {
        return text("note_text", FunctionDescriptor.of(ADDRESS, ValueLayout.JAVA_INT), note);
    }

    private static String text(String name, FunctionDescriptor descriptor, Object... args) {
        try (var arena = Arena.ofConfined()) {
            var pointer = (MemorySegment) LINKER.downcallHandle(symbol(name), descriptor).invokeWithArguments(args);
            return pointer.reinterpret(4096, arena, null).getString(0);
        } catch (Throwable ex) {
            throw propagate(ex);
        }
    }

    static RuntimeException propagate(Throwable ex) {
        if (ex instanceof Error error) throw error;
        if (ex instanceof RuntimeException runtime) return runtime;
        return new IllegalStateException("Native invocation failed", ex);
    }

    static MemorySegment array(Arena arena, double[] values) {
        var result = arena.allocate(Math.max(1L, (long) values.length * 8), 8);
        MemorySegment.copy(values, 0, result, ValueLayout.JAVA_DOUBLE, 0, values.length);
        return result;
    }

    static MemorySegment array(Arena arena, float[] values) {
        var result = arena.allocate(Math.max(1L, (long) values.length * 4), 4);
        MemorySegment.copy(values, 0, result, ValueLayout.JAVA_FLOAT, 0, values.length);
        return result;
    }

    static MemorySegment array(Arena arena, long[] values) {
        var result = arena.allocate(Math.max(1L, (long) values.length * 8), 8);
        MemorySegment.copy(values, 0, result, SIZE, 0, values.length);
        return result;
    }

    static final class Call implements AutoCloseable {
        final Arena arena = Arena.ofConfined();
        final MemorySegment detail = arena.allocate(208, 8);
        private Throwable callbackFailure;
        private Activity.ActivityCallback callback64;
        private Activity.ActivityCallbackF32 callback32;

        MemorySegment array(double[] values) { return NativeSupport.array(arena, values); }
        MemorySegment array(float[] values) { return NativeSupport.array(arena, values); }
        MemorySegment model(Object value) {
            return switch (value) {
                case Activity.Interaction model -> model.encode(arena);
                case Activity.InteractionF32 model -> model.encode(arena);
                case Activity.Nrtl model -> model.encode(arena);
                case Activity.NrtlF32 model -> model.encode(arena);
                case Activity.Uniquac model -> model.encode(arena);
                case Activity.UniquacF32 model -> model.encode(arena);
                case Activity.Regular model -> model.encode(arena);
                case Activity.RegularF32 model -> model.encode(arena);
                case Activity.Groups model -> model.encode(arena);
                case Activity.GroupsF32 model -> model.encode(arena);
                case Activity.Unifac model -> model.encode(arena);
                case Activity.UnifacF32 model -> model.encode(arena);
                case null -> throw new NullPointerException("model");
                default -> throw new IllegalArgumentException("Unknown model type");
            };
        }

        MemorySegment allocate(String type, long count) {
            int width = type.equals("float") ? 4 : 8;
            return arena.allocate(Math.max(1L, Math.multiplyExact(count, width)), width);
        }

        void invoke(String name, String types, Object... args) {
            MemoryLayout[] layouts = new MemoryLayout[types.length()];
            for (int i = 0; i < layouts.length; i++) {
                layouts[i] = switch (types.charAt(i)) {
                    case 'd' -> ValueLayout.JAVA_DOUBLE;
                    case 'f' -> ValueLayout.JAVA_FLOAT;
                    case 's' -> SIZE;
                    case 'p' -> ADDRESS;
                    default -> throw new IllegalArgumentException("Unknown native type");
                };
            }
            int status;
            try {
                status = (int) LINKER.downcallHandle(symbol(name),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts)).invokeWithArguments(args);
            } catch (Throwable ex) {
                throw propagate(ex);
            }
            if (callbackFailure != null) throw propagate(callbackFailure);
            if (status != 0) throw new ActivityException(status, detail);
        }

        MemorySegment callback(Activity.ActivityCallback value) {
            callback64 = java.util.Objects.requireNonNull(value);
            return stub("evaluate64", double.class);
        }

        MemorySegment callbackF32(Activity.ActivityCallbackF32 value) {
            callback32 = java.util.Objects.requireNonNull(value);
            return stub("evaluate32", float.class);
        }

        private MemorySegment stub(String name, Class<?> resultType) {
            try {
                var handle = MethodHandles.lookup().findVirtual(Call.class, name,
                    MethodType.methodType(resultType, MemorySegment.class, long.class, MemorySegment.class)).bindTo(this);
                return LINKER.upcallStub(handle, FunctionDescriptor.of(
                    resultType == float.class ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE,
                    ADDRESS, SIZE, ADDRESS), arena);
            } catch (ReflectiveOperationException ex) {
                throw new IllegalStateException(ex);
            }
        }

        private double evaluate64(MemorySegment input, long count, MemorySegment output) {
            if (callbackFailure != null) return Double.NaN;
            try {
                var values = input.reinterpret(Math.multiplyExact(count, 8)).toArray(ValueLayout.JAVA_DOUBLE);
                var result = new double[Math.toIntExact(count)];
                callback64.evaluate(values, result);
                MemorySegment.copy(result, 0, output.reinterpret(count * 8), ValueLayout.JAVA_DOUBLE, 0, result.length);
                return 0;
            } catch (Throwable ex) {
                callbackFailure = ex;
                return Double.NaN;
            }
        }

        private float evaluate32(MemorySegment input, long count, MemorySegment output) {
            if (callbackFailure != null) return Float.NaN;
            try {
                var values = input.reinterpret(Math.multiplyExact(count, 4)).toArray(ValueLayout.JAVA_FLOAT);
                var result = new float[Math.toIntExact(count)];
                callback32.evaluate(values, result);
                MemorySegment.copy(result, 0, output.reinterpret(count * 4), ValueLayout.JAVA_FLOAT, 0, result.length);
                return 0;
            } catch (Throwable ex) {
                callbackFailure = ex;
                return Float.NaN;
            }
        }

        double doubleValue(MemorySegment value) { return value.get(ValueLayout.JAVA_DOUBLE, 0); }
        float floatValue(MemorySegment value) { return value.get(ValueLayout.JAVA_FLOAT, 0); }
        double[] doubleArray(MemorySegment value, int count) {
            return value.asSlice(0, (long) count * 8).toArray(ValueLayout.JAVA_DOUBLE);
        }
        float[] floatArray(MemorySegment value, int count) {
            return value.asSlice(0, (long) count * 4).toArray(ValueLayout.JAVA_FLOAT);
        }

        @Override
        public void close() { arena.close(); }
    }
}
