package com.ricemath.fluidnetwork;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

/** One call of a C function. It owns a confined arena that it closes after the call. */
final class Call implements AutoCloseable {
    private static final ValueLayout D = ValueLayout.JAVA_DOUBLE;
    private static final ValueLayout F = ValueLayout.JAVA_FLOAT;
    private static final ValueLayout I = ValueLayout.JAVA_INT;
    private static final ValueLayout L = ValueLayout.JAVA_LONG;
    private static final ValueLayout P = ValueLayout.ADDRESS;

    private final Arena arena = Arena.ofConfined();
    private final String name;
    private final boolean single;
    private final List<MemoryLayout> types = new ArrayList<>();
    private final List<Object> values = new ArrayList<>();

    Call(String base, boolean single) {
        this.name = "rm_fluidnetwork_" + base + (single ? "_f32" : "");
        this.single = single;
    }

    Arena arena() {
        return arena;
    }

    int width() {
        return single ? 4 : 8;
    }

    Call real(double value) {
        if (single) {
            types.add(F);
            values.add((float) value);
        } else {
            types.add(D);
            values.add(value);
        }
        return this;
    }

    Call int32(int value) {
        types.add(I);
        values.add(value);
        return this;
    }

    Call size(long value) {
        types.add(L);
        values.add(value);
        return this;
    }

    Call struct(MemoryLayout layout, MemorySegment segment) {
        types.add(layout);
        values.add(segment);
        return this;
    }

    Call pointer(MemorySegment segment) {
        types.add(P);
        values.add(segment);
        return this;
    }

    /** Allocates the number of real values, at least one, and returns the segment without adding it. */
    MemorySegment reals(int count) {
        return arena.allocate((long) Math.max(count, 1) * width(), 8);
    }

    void put(MemorySegment segment, int index, double value) {
        if (single) {
            segment.setAtIndex(ValueLayout.JAVA_FLOAT, index, (float) value);
        } else {
            segment.setAtIndex(ValueLayout.JAVA_DOUBLE, index, value);
        }
    }

    double get(MemorySegment segment, int index) {
        return single ? segment.getAtIndex(ValueLayout.JAVA_FLOAT, index)
                : segment.getAtIndex(ValueLayout.JAVA_DOUBLE, index);
    }

    MemorySegment copy(double[] data) {
        MemorySegment segment = reals(data.length);
        for (int i = 0; i < data.length; i++) {
            put(segment, i, data[i]);
        }
        return segment;
    }

    double[] read(MemorySegment segment, int count) {
        double[] out = new double[count];
        for (int i = 0; i < count; i++) {
            out[i] = get(segment, i);
        }
        return out;
    }

    /** Adds a real slice as a pointer; the caller adds the length. */
    Call in(double[] data) {
        return pointer(copy(data));
    }

    /** Adds an output of the number of real values and returns its segment. */
    MemorySegment out(int count) {
        MemorySegment segment = reals(count);
        pointer(segment);
        return segment;
    }

    /** Adds an output of the number of size_t values and returns its segment. */
    MemorySegment outSizes(int count) {
        MemorySegment segment = arena.allocate((long) Math.max(count, 1) * 8, 8);
        pointer(segment);
        return segment;
    }

    Call inSizes(long[] data) {
        MemorySegment segment = arena.allocate((long) Math.max(data.length, 1) * 8, 8);
        for (int i = 0; i < data.length; i++) {
            segment.setAtIndex(ValueLayout.JAVA_LONG, i, data[i]);
        }
        return pointer(segment);
    }

    /** Adds the UTF-8 bytes of a text as a pointer and a length. */
    Call text(String text) {
        byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
        MemorySegment segment = arena.allocate(Math.max(bytes.length, 1), 1);
        MemorySegment.copy(bytes, 0, segment, ValueLayout.JAVA_BYTE, 0, bytes.length);
        pointer(segment);
        return size(bytes.length);
    }

    /** Adds the error detail, calls the function and throws the library error when the status is not zero. */
    void run() {
        MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
        pointer(detail);
        FunctionDescriptor descriptor = FunctionDescriptor.of(I, types.toArray(new MemoryLayout[0]));
        MethodHandle handle = Native.handle(name, descriptor);
        int status;
        try {
            status = (int) handle.invokeWithArguments(values);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("call of " + name + " failed", error);
        }
        if (status != 0) {
            throw error(status, detail);
        }
    }

    static FluidNetworkException error(int status, MemorySegment detail) {
        int code = detail.get(ValueLayout.JAVA_INT, 0);
        if (code == 0) {
            code = status;
        }
        int set = detail.get(ValueLayout.JAVA_INT, 4);
        long[] counts = {
            detail.get(ValueLayout.JAVA_LONG, 8), detail.get(ValueLayout.JAVA_LONG, 16),
            detail.get(ValueLayout.JAVA_LONG, 24)
        };
        double[] numbers = {detail.get(ValueLayout.JAVA_DOUBLE, 32), detail.get(ValueLayout.JAVA_DOUBLE, 40)};
        String field = detail.getString(48);
        String reason = detail.getString(80);
        return new FluidNetworkException(ErrorKind.fromCode(code), code >>> 8, set, counts, numbers, field,
                reason);
    }

    @Override
    public void close() {
        arena.close();
    }
}
