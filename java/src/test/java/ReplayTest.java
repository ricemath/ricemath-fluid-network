import com.ricemath.fluidnetwork.FluidNetwork;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.function.Function;

/** Replays the repository fixture tests/fixtures/values.tsv through the Java binding. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double[] parse(String text) {
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = Double.parseDouble(parts[i]);
        }
        return out;
    }

    public static void main(String[] args) throws IOException {
        // Scalar functions take the arguments as they are; pair functions take the entry first.
        Map<String, Function<double[], Double>> scalar = Map.of(
                "reynolds", a -> FluidNetwork.reynolds(a[0], a[1], a[2]),
                "darcy_friction_factor", a -> FluidNetwork.darcyFrictionFactor(a[0], a[1]),
                "churchill_friction_factor", a -> FluidNetwork.churchillFrictionFactor(a[0], a[1]),
                "haaland_friction_factor", a -> FluidNetwork.haalandFrictionFactor(a[0], a[1]),
                "hazen_williams_resistance", a -> FluidNetwork.hazenWilliamsResistance(a[0], a[1], a[2]));
        Map<String, Function<double[], double[]>> pair = Map.of(
                "hazen_williams_loss", a -> FluidNetwork.hazenWilliamsLoss(a[0], a[1], a[2], a[3]),
                "darcy_weisbach_loss", a -> FluidNetwork.darcyWeisbachLoss(a[0], a[1], a[2], a[3], a[4]),
                "colebrook_friction_factor", a -> FluidNetwork.colebrookFrictionFactor(a[0], a[1]),
                "manning_loss", a -> FluidNetwork.manningLoss(a[0], a[1], a[2], a[3]),
                "minor_loss", a -> FluidNetwork.minorLoss(a[0], a[1], a[2]),
                "emitter_flow", a -> FluidNetwork.emitterFlow(a[0], a[1], a[2]),
                "pressure_demand", a -> FluidNetwork.pressureDemand(a[0], a[1], a[2], a[3], a[4]));
        double eps = Math.ulp(1.0);
        int checked = 0;
        List<String> lines = Files.readAllLines(Path.of("tests/fixtures/values.tsv"));
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t");
            if (f.length < 6 || !f[2].equals("-")) {
                continue;
            }
            double[] in = parse(f[1]);
            double expected = Double.parseDouble(f[3]);
            double scale = Double.parseDouble(f[4]);
            double k = Double.parseDouble(f[5]);
            double got;
            if (scalar.containsKey(f[0])) {
                got = scalar.get(f[0]).apply(in);
            } else if (pair.containsKey(f[0])) {
                double[] rest = new double[in.length - 1];
                System.arraycopy(in, 1, rest, 0, rest.length);
                got = pair.get(f[0]).apply(rest)[(int) in[0]];
            } else {
                continue;
            }
            double bound = k * (eps * scale + Double.MIN_NORMAL);
            if (!(Math.abs(got - expected) <= bound)) {
                throw new AssertionError(f[0] + " " + f[1] + ": got " + got + ", fixture " + expected);
            }
            checked++;
        }
        if (checked < 100) {
            throw new AssertionError("only " + checked + " fixture rows were replayed");
        }
        System.out.println("ReplayTest ok: " + checked + " rows");
    }
}
