import com.ricemath.fluidnetwork.FluidNetwork;
import com.ricemath.fluidnetwork.Measured;
import com.ricemath.fluidnetwork.Uncertain;

/** Runs the plain and the measured example of java/README.md and compares the nominal bits. */
public final class ExamplesTest {
    private ExamplesTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double plain = FluidNetwork.reynolds(0.1, 0.2, 1e-6);
        Uncertain measured = FluidNetwork.reynolds(
                new Measured(0.1, 0.002), new Measured(0.2, 0.001), Measured.exact(1e-6));
        if (Double.doubleToRawLongBits(plain) != Double.doubleToRawLongBits(measured.value())) {
            throw new AssertionError("nominal bits differ");
        }
        String line = String.format("measured %.6f std_dev %.6f", measured.value(), measured.stdDev());
        if (!line.equals("measured 636619.772368 std_dev 13124.252824")) {
            throw new AssertionError(line);
        }
        float single = FluidNetwork.reynolds(0.1f, 0.2f, 1e-6f);
        if (!(single > 0.0f)) {
            throw new AssertionError("float call");
        }
        System.out.println("ExamplesTest ok");
    }
}
