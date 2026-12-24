import com.ricemath.fluidnetwork.ErrorKind;
import com.ricemath.fluidnetwork.FluidNetwork;
import com.ricemath.fluidnetwork.FluidNetworkException;
import com.ricemath.fluidnetwork.Measured;
import com.ricemath.fluidnetwork.Uncertain;
import com.ricemath.fluidnetwork.Warning;
import java.util.List;

/** Tests of the measured numbers, the uncertain results and the binding errors. */
public final class MeasuredTest {
    private MeasuredTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /** Runs every check; each one is small and needs no more than a call of the C library. */
    public static void run() {
        preservesValues();
        rejectsBadStdDev();
        availableWithWarning();
        unavailableKeepsReason();
        propagatesThroughC();
        plainUnchanged();
    }

    public static void main(String[] args) {
        run();
        System.out.println("MeasuredTest ok");
    }

    private static void preservesValues() {
        Measured m = new Measured(2.5, 0.25);
        check(m.value() == 2.5 && m.stdDev() == 0.25, "Measured keeps its fields");
        Measured e = Measured.exact(-3.0);
        check(e.value() == -3.0 && e.stdDev() == 0.0, "exact has zero std dev");
        check(new Measured(1.0, 0.0).equals(Measured.exact(1.0)), "zero std dev is allowed");
    }

    private static void rejectsBadStdDev() {
        double[] bad = {-1.0, Double.POSITIVE_INFINITY, Double.NaN};
        for (double sd : bad) {
            try {
                new Measured(1.0, sd);
                throw new AssertionError("no error for std dev " + sd);
            } catch (FluidNetworkException error) {
                check(error.kind() == ErrorKind.INVALID_STD_DEV, "kind for " + sd);
                check(error.field().equals("std_dev"), "field for " + sd);
                check(error.foundValue().isPresent(), "found value for " + sd);
            }
        }
    }

    private static void availableWithWarning() {
        Uncertain u = Uncertain.available("f", 0.03, 0.001, new double[] {-1e-6, 2.0},
                List.of(new Warning("near_limit", "re")));
        check(u.isAvailable(), "available");
        check(u.value() == 0.03 && u.stdDev() == 0.001, "value and std dev");
        check(u.gradient().length == 2 && u.gradient()[1] == 2.0, "gradient");
        check(u.warnings().size() == 1 && u.warnings().get(0).kind().equals("near_limit")
                && u.warnings().get(0).input().equals("re"), "warnings");
        check(u.toString().contains("near_limit") && u.toString().contains("re"), "text names the warning");
    }

    private static void unavailableKeepsReason() {
        Uncertain u = Uncertain.unavailable("f", "seam");
        check(!u.isAvailable(), "not available");
        try {
            u.value();
            throw new AssertionError("no error for an unavailable value");
        } catch (FluidNetworkException error) {
            check(error.kind() == ErrorKind.UNAVAILABLE_OUTPUT, "kind");
            check(error.field().equals("f") && error.reason().equals("seam"), "output and reason");
        }
    }

    private static void propagatesThroughC() {
        double re = 1.0e5;
        double rr = 1.0e-3;
        Uncertain u = FluidNetwork.darcyFrictionFactor(new Measured(re, 1.0e3), new Measured(rr, 1.0e-5));
        check(u.isAvailable(), "propagated result is available");
        check(u.value() == FluidNetwork.darcyFrictionFactor(re, rr), "value equals the plain call");
        check(u.stdDev() > 0.0 && u.gradient().length == 2, "std dev and gradient");
        Uncertain exact = FluidNetwork.darcyFrictionFactor(Measured.exact(re), Measured.exact(rr));
        check(exact.stdDev() == 0.0, "exact inputs give zero std dev");
    }

    private static void plainUnchanged() {
        check(FluidNetwork.darcyFrictionFactor(1.0e5, 1.0e-3) > 0.0, "plain call still works");
        try {
            FluidNetwork.darcyFrictionFactor(-1.0, 0.0);
            throw new AssertionError("plain call accepted a bad input");
        } catch (FluidNetworkException error) {
            check(error.kind() == ErrorKind.INVALID_INPUT, "plain error kind unchanged");
        }
    }
}
