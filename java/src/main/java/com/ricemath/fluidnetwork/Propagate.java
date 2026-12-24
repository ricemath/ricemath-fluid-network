package com.ricemath.fluidnetwork;

import java.lang.System.Logger;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.List;

/** Calls a C propagate function and decodes the outputs and their notes. */
final class Propagate {
    private static final int NOTE_NEAR_LIMIT = 1;
    private static final int NOTE_UNAVAILABLE = 2;
    private static final Logger LOG = System.getLogger("com.ricemath.fluidnetwork");

    private Propagate() {
    }

    /** Runs the propagate function of base for independent measured inputs in the plain-call order. */
    static Uncertain[] run(String base, String[] inputNames, String[] outputNames, Measured[] inputs) {
        double[] values = new double[inputs.length];
        double[] deviations = new double[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            values[i] = inputs[i].value();
            deviations[i] = inputs[i].stdDev();
        }
        return run(base, inputNames, outputNames, values, deviations, null);
    }

    /** Runs the propagate function of base; corr is null (identity) or an n by n correlation matrix. */
    static Uncertain[] run(String base, String[] inputNames, String[] outputNames, double[] values,
            double[] deviations, double[][] corr) {
        int n = inputNames.length;
        int m = outputNames.length;
        if (values == null || deviations == null || values.length != n || deviations.length != n) {
            throw new IllegalArgumentException(base + " needs " + n + " values and standard deviations");
        }
        for (int i = 0; i < n; i++) {
            if (!Double.isFinite(deviations[i]) || deviations[i] < 0.0) {
                throw FluidNetworkException.invalidStdDev(inputNames[i], deviations[i]);
            }
        }
        if (corr != null) {
            if (corr.length != n) {
                throw new IllegalArgumentException(base + " needs a " + n + " by " + n + " correlation matrix");
            }
            for (double[] row : corr) {
                if (row == null || row.length != n) {
                    throw new IllegalArgumentException(base + " needs a " + n + " by " + n
                            + " correlation matrix");
                }
            }
        }
        try (Call c = new Call(base + "_propagate", false)) {
            c.in(values);
            c.in(deviations);
            if (corr == null) {
                c.pointer(MemorySegment.NULL);
            } else {
                double[] flat = new double[n * n];
                for (int i = 0; i < n; i++) {
                    System.arraycopy(corr[i], 0, flat, i * n, n);
                }
                c.in(flat);
            }
            MemorySegment outValue = c.out(m);
            MemorySegment outDeviation = c.out(m);
            MemorySegment outNote = c.arena().allocate((long) m * 4, 4);
            c.pointer(outNote);
            MemorySegment outGradient = c.out(m * n);
            c.run();
            Uncertain[] result = new Uncertain[m];
            boolean near = false;
            String nearInput = "";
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
                if (kind == NOTE_NEAR_LIMIT && !near) {
                    near = true;
                    nearInput = input;
                }
                result[k] = Uncertain.available(outputNames[k], c.get(outValue, k), c.get(outDeviation, k),
                        c.read(outGradient.asSlice((long) k * n * 8, (long) n * 8), n), warnings);
            }
            if (near) {
                LOG.log(Logger.Level.WARNING, base + ": near_limit: " + nearInput);
            }
            return result;
        }
    }
}
