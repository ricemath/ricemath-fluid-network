package com.ricemath.fluidnetwork;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.List;

/** Calls a C propagate function for independent inputs and decodes the outputs and their notes. */
final class Propagate {
    private static final int NOTE_NEAR_LIMIT = 1;
    private static final int NOTE_UNAVAILABLE = 2;

    private Propagate() {
    }

    /** Runs the propagate function of base; inputs and outputs are in the plain-call order. */
    static Uncertain[] run(String base, String[] inputNames, String[] outputNames, Measured[] inputs) {
        int n = inputs.length;
        int m = outputNames.length;
        try (Call c = new Call(base + "_propagate", false)) {
            double[] values = new double[n];
            double[] deviations = new double[n];
            for (int i = 0; i < n; i++) {
                values[i] = inputs[i].value();
                deviations[i] = inputs[i].stdDev();
            }
            c.in(values);
            c.in(deviations);
            c.pointer(MemorySegment.NULL);
            MemorySegment outValue = c.out(m);
            MemorySegment outDeviation = c.out(m);
            MemorySegment outNote = c.arena().allocate((long) m * 4, 4);
            c.pointer(outNote);
            MemorySegment outGradient = c.out(m * n);
            c.run();
            Uncertain[] result = new Uncertain[m];
            for (int k = 0; k < m; k++) {
                int note = outNote.getAtIndex(ValueLayout.JAVA_INT, k);
                int kind = note & 0xff;
                int position = (note >>> 8) - 1;
                String input = position >= 0 && position < n ? inputNames[position] : "";
                if (kind == NOTE_UNAVAILABLE) {
                    result[k] = Uncertain.unavailable(outputNames[k], "no standard deviation is available"
                            + (input.isEmpty() ? "" : " because of " + input));
                    continue;
                }
                List<Warning> warnings = kind == NOTE_NEAR_LIMIT
                        ? List.of(new Warning("near_limit", input)) : List.of();
                result[k] = Uncertain.available(outputNames[k], c.get(outValue, k), c.get(outDeviation, k),
                        c.read(outGradient.asSlice((long) k * n * 8, (long) n * 8), n), warnings);
            }
            return result;
        }
    }
}
