import com.ricemath.fluidnetwork.ErrorKind;
import com.ricemath.fluidnetwork.FluidNetwork;
import com.ricemath.fluidnetwork.FluidNetworkException;
import com.ricemath.fluidnetwork.Measured;
import com.ricemath.fluidnetwork.Uncertain;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Tests of the Measured overloads and the Propagate methods of every function in scope. */
public final class PropagateTest {
    private static final String[][] CASES = {
        {"reynolds", "0.01", "0.1", "1e-6"},
        {"darcyFrictionFactor", "1e5", "1e-3"},
        {"colebrookFrictionFactor", "1e5", "1e-3"},
        {"churchillFrictionFactor", "1e5", "1e-3"},
        {"haalandFrictionFactor", "1e5", "1e-3"},
        {"darcyWeisbachLoss", "0.01", "100", "0.2", "1e-4", "1e-6"},
        {"emitterFlow", "0.5", "0.5", "10"},
        {"pressureDemand", "0.01", "0", "20", "10", "0.5"},
        {"hazenWilliamsResistance", "100", "0.2", "120"},
        {"hazenWilliamsLoss", "0.01", "100", "0.2", "120"},
        {"manningLoss", "0.01", "100", "0.2", "0.013"},
        {"minorLoss", "0.01", "0.2", "5"},
        {"pumpCurveOnePoint", "0.05", "30"},
        {"bulkDecay", "1.0", "1e-5", "100"},
        {"wallRateFirstOrder", "1e-6", "1e-4", "0.1"},
        {"pipeTravelTime", "100", "0.2", "0.01"},
        {"pipeStepOutletLag", "1", "0.5", "1e-5", "100", "50"},
        {"tankCmixStep", "100", "1", "0.5", "0.1", "0.05", "10"},
        {"hazenWilliamsLossRhw", "0.01", "100", "0.2", "120"},
        {"darcyWeisbachLossCw", "0.01", "100", "0.2", "1e-4", "1e-6"},
    };

    private PropagateTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /** Runs every check. */
    public static void main(String[] args) throws Exception {
        everyFunctionKeepsPlainBits();
        matchesReferenceTable();
        correlationAndExact();
        nearLimitLogsOnce();
        nativeErrorsKeepContext();
        jumpIsNotReturned();
        System.out.println("PropagateTest ok");
    }

    private static double[] inputs(String[] c) {
        double[] v = new double[c.length - 1];
        for (int i = 0; i < v.length; i++) {
            v[i] = Double.parseDouble(c[i + 1]);
        }
        return v;
    }

    private static Method find(String name, Class<?> type, int n) throws Exception {
        Class<?>[] types = new Class<?>[n];
        java.util.Arrays.fill(types, type);
        return FluidNetwork.class.getMethod(name, types);
    }

    private static Object call(Method m, Object[] args) throws Exception {
        try {
            return m.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw e;
        }
    }

    private static void everyFunctionKeepsPlainBits() throws Exception {
        for (String[] c : CASES) {
            double[] v = inputs(c);
            Object[] plainArgs = new Object[v.length];
            Object[] measuredArgs = new Object[v.length];
            for (int i = 0; i < v.length; i++) {
                plainArgs[i] = v[i];
                measuredArgs[i] = Measured.exact(v[i]);
            }
            Object plain = call(find(c[0], double.class, v.length), plainArgs);
            Object measured = call(find(c[0], Measured.class, v.length), measuredArgs);
            double[] want = plain instanceof double[] a ? a : new double[] {(Double) plain};
            Uncertain[] got = measured instanceof Uncertain[] a ? a : new Uncertain[] {(Uncertain) measured};
            check(want.length == got.length, c[0] + " output count");
            for (int k = 0; k < want.length; k++) {
                check(Double.doubleToRawLongBits(want[k]) == Double.doubleToRawLongBits(got[k].value()),
                        c[0] + " nominal bits " + k);
                check(got[k].stdDev() == 0.0 && got[k].gradient().length == v.length, c[0] + " exact " + k);
            }
            Uncertain[] arrays = (Uncertain[]) FluidNetwork.class.getMethod(c[0] + "Propagate", double[].class,
                    double[].class, double[][].class).invoke(null, v, new double[v.length], null);
            check(arrays.length == want.length, c[0] + " array form");
        }
    }

    private static void matchesReferenceTable() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] f = line.split("\t");
            String name = camel(f[0]);
            double[] x = java.util.Arrays.stream(f[2].split(",")).mapToDouble(Double::parseDouble).toArray();
            double[] g = java.util.Arrays.stream(f[3].split(",")).mapToDouble(Double::parseDouble).toArray();
            Uncertain[] u = (Uncertain[]) FluidNetwork.class.getMethod(name + "Propagate", double[].class,
                    double[].class, double[][].class).invoke(null, x, new double[x.length], null);
            double[] got = u[Integer.parseInt(f[1])].gradient();
            for (int i = 0; i < g.length; i++) {
                check(Math.abs(got[i] - g[i]) <= 1e-6 * Math.abs(g[i]) + 1e-300, f[0] + " gradient " + i);
            }
            rows++;
        }
        check(rows > 0, "reference rows read");
    }

    private static String camel(String snake) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char ch : snake.toCharArray()) {
            if (ch == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(ch) : ch);
                up = false;
            }
        }
        return b.toString();
    }

    private static void correlationAndExact() {
        double[] x = {1.0e5, 1.0e-3};
        double[] u = {100.0, 1.0e-5};
        double[][] id = {{1, 0}, {0, 1}};
        Uncertain none = FluidNetwork.darcyFrictionFactorPropagate(x, u, null)[0];
        Uncertain ident = FluidNetwork.darcyFrictionFactorPropagate(x, u, id)[0];
        check(none.stdDev() == ident.stdDev(), "omitted correlation is the identity");
        double r = 0.6;
        Uncertain corr = FluidNetwork.darcyFrictionFactorPropagate(x, u, new double[][] {{1, r}, {r, 1}})[0];
        double[] g = corr.gradient();
        double variance = g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1] + 2 * g[0] * g[1] * u[0] * u[1] * r;
        check(Math.abs(corr.stdDev() * corr.stdDev() - variance) <= 1e-9 * variance, "correlated variance");
        Uncertain partial = FluidNetwork.darcyFrictionFactorPropagate(x, new double[] {100.0, 0.0}, null)[0];
        check(Math.abs(partial.stdDev() - Math.abs(g[0]) * 100.0) <= 1e-9 * partial.stdDev(), "partly exact");
        check(FluidNetwork.darcyFrictionFactorPropagate(x, new double[2], null)[0].stdDev() == 0.0, "all exact");
    }

    private static void nearLimitLogsOnce() {
        List<LogRecord> seen = new ArrayList<>();
        Logger logger = Logger.getLogger("com.ricemath.fluidnetwork");
        Handler handler = new Handler() {
            @Override
            public void publish(LogRecord record) {
                seen.add(record);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        logger.addHandler(handler);
        try {
            Uncertain u = FluidNetwork.darcyFrictionFactor(new Measured(100.0, 80.0), Measured.exact(1.0e-3));
            check(u.isAvailable() && u.warnings().size() == 1, "full result with a warning");
            check(u.warnings().get(0).kind().equals("near_limit"), "warning kind");
            check(u.toString().contains("near_limit") && u.toString().contains("re"), "text names the input");
            long warnings = seen.stream().filter(r -> r.getLevel() == Level.WARNING).count();
            check(warnings == 1, "one WARNING record, found " + warnings);
        } finally {
            logger.removeHandler(handler);
        }
    }

    private static void nativeErrorsKeepContext() {
        try {
            FluidNetwork.darcyFrictionFactor(new Measured(-1.0, 0.1), Measured.exact(0.0));
            throw new AssertionError("no error for a nominal value out of range");
        } catch (FluidNetworkException error) {
            check(error.kind() == ErrorKind.INVALID_INPUT, "kind " + error.kind());
            check(!error.field().isEmpty() && !error.reason().isEmpty(), "field and reason");
        }
    }

    private static void jumpIsNotReturned() {
        try {
            Uncertain u = FluidNetwork.pipeStepOutletLag(Measured.exact(1.0), Measured.exact(0.5),
                    Measured.exact(1.0e-5), new Measured(100.0, 1.0), Measured.exact(100.0));
            check(!u.isAvailable(), "a jump gives no result");
        } catch (FluidNetworkException error) {
            check(error.kind() != null, "binding exception for a jump");
        }
    }
}
