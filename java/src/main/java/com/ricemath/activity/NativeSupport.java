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

    interface Model {
        MemorySegment encode(Arena arena);
    }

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
        try (var resource = NativeSupport.class.getResourceAsStream("/com/ricemath/activity/native/" + file)) {
            if (resource != null) {
                Path copy = Files.createTempFile("ricemath-activity-", "-" + file);
                copy.toFile().deleteOnExit();
                Files.copy(resource, copy, StandardCopyOption.REPLACE_EXISTING);
                System.load(copy.toAbsolutePath().toString());
                return SymbolLookup.loaderLookup();
            }
        } catch (IOException | UnsatisfiedLinkError | RuntimeException ex) {
            errors.append("\njar: ").append(ex.getMessage());
        }
        try {
            System.loadLibrary("ricemath_activity_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError ex) {
            var failure = new UnsatisfiedLinkError("Cannot load " + file +
                "; set -Dricemath.activity.lib=/path/" + file +
                " or RICEMATH_ACTIVITY_LIB, or provide the library in the jar or java.library.path" + errors);
            failure.initCause(ex);
            throw failure;
        }
    }

    private static MemorySegment symbol(String name) {
        return LIBRARY.find("rm_activity_" + name).orElseThrow(() ->
            new UnsatisfiedLinkError("Missing C export rm_activity_" + name));
    }

    static String version() {
        return text("version", FunctionDescriptor.of(ADDRESS));
    }

    static String kindName(int kind) {
        return text("error_kind_name", FunctionDescriptor.of(ADDRESS, ValueLayout.JAVA_INT), kind);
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
        MemorySegment model(Model value) { return value.encode(arena); }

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
