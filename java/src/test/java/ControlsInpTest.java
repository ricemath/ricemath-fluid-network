import com.ricemath.fluidnetwork.FluidNetwork;
import com.ricemath.fluidnetwork.FluidNetwork.InpPump;
import com.ricemath.fluidnetwork.FluidNetwork.InpValve;
import com.ricemath.fluidnetwork.FluidNetworkException;
import java.util.Arrays;
import java.util.Optional;

/** Tests the controls and the pump and valve readers. The numbers are test numbers, as in capi/tests/controls.rs. */
public final class ControlsInpTest {
    private ControlsInpTest() {
    }

    private static void check(boolean ok, String label) {
        if (!ok) {
            throw new AssertionError(label);
        }
    }

    private static void rejects(Runnable run, String label) {
        try {
            run.run();
        } catch (FluidNetworkException | IllegalArgumentException expected) {
            return;
        }
        throw new AssertionError(label + ": no error");
    }

    private static float[] narrow(double[] data) {
        float[] out = new float[data.length];
        for (int i = 0; i < data.length; i++) {
            out[i] = (float) data[i];
        }
        return out;
    }

    public static void main(String[] args) {
        double[] elevations = {0};
        double[] fixed = {50};
        double[] simple = {0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10};
        double[] rules = {1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0};

        // Given a time of 10 s, when apply_time runs, then link 1 gets the setting 5.
        double[] links = {1, 1, 1, 2};
        check(FluidNetwork.controlsApplyTime(elevations, fixed, simple, rules, 0, true, 10, links), "time changed");
        check(links[3] == 5, "time setting " + Arrays.toString(links));
        float[] single = {1, 1, 1, 2};
        check(FluidNetwork.controlsApplyTime(narrow(elevations), narrow(fixed), narrow(simple), narrow(rules), 0f,
                true, 10f, single), "time changed f32");
        check(single[3] == 5f, "time setting f32");

        // Given a high head, when apply_pressure runs, then link 0 closes.
        links = new double[] {1, 1, 1, 2};
        check(FluidNetwork.controlsApplyPressure(elevations, fixed, simple, rules, new double[] {80}, links),
                "pressure changed");
        check(links[0] == 0, "pressure closes link 0");
        single = new float[] {1, 1, 1, 2};
        check(FluidNetwork.controlsApplyPressure(narrow(elevations), narrow(fixed), narrow(simple), narrow(rules),
                new float[] {80f}, single), "pressure changed f32");
        check(single[0] == 0f, "pressure closes link 0 f32");

        // Given an open link 0, when apply_rules runs, then next closes link 1 and links stays.
        links = new double[] {1, 1, 1, 2};
        double[] next = new double[4];
        check(FluidNetwork.controlsApplyRules(elevations, fixed, simple, rules, new double[] {20}, 0, links, next),
                "rules changed");
        check(next[2] == 0 && links[2] == 1, "rules close link 1 in next only");
        float[] nextSingle = new float[4];
        check(FluidNetwork.controlsApplyRules(narrow(elevations), narrow(fixed), narrow(simple), narrow(rules),
                new float[] {20f}, 0f, new float[] {1, 1, 1, 2}, nextSingle), "rules changed f32");
        check(nextSingle[2] == 0f, "rules close link 1 f32");

        // Given invalid input, when a controls call runs, then it throws.
        rejects(() -> FluidNetwork.controlsApplyTime(elevations, fixed, simple, rules, 0, false, Double.NaN,
                new double[] {1, 1, 1, 2}), "NaN time");
        rejects(() -> FluidNetwork.controlsApplyPressure(elevations, fixed, simple, rules, new double[] {80},
                new double[] {1, 1, 1}), "odd links");
        rejects(() -> FluidNetwork.controlsApplyRules(elevations, fixed, simple, rules, new double[] {80}, 0,
                new double[] {1, 1}, new double[4]), "next length");

        // Given a PUMPS section, when a pump is read, then the fields match the text.
        String pumps = "[PUMPS]\nA N1 N2 head C1\nB N2 N3 power 7.5 speed 0.8\nC N1 N2 bogus 1";
        InpPump a = FluidNetwork.inpPumpRead(pumps, 0).orElseThrow();
        check(a.id().equals("A") && a.node1().equals("N1") && a.node2().equals("N2") && a.curve().equals("C1")
                && !a.hasPower() && a.speed() == 1.0, "pump A");
        InpPump b = FluidNetwork.inpPumpReadF32(pumps, 1).orElseThrow();
        check(b.id().equals("B") && b.hasPower() && b.power() == 7.5 && Math.abs(b.speed() - 0.8) < 1e-6, "pump B");
        check(FluidNetwork.inpPumpRead("[PUMPS]\nA N1 N2", 1).isEmpty(), "pump absent");
        rejects(() -> FluidNetwork.inpPumpRead(pumps, 2), "pump bad keyword");

        // Given a VALVES section, when a valve is read, then the fields match the text.
        String valves = "[VALVES]\nV1 A B 300 prv 40\nV2 B C 200 TCV 2.5 0.3\nV3 B C 1 XXX 1";
        InpValve v = FluidNetwork.inpValveRead(valves, 1).orElseThrow();
        check(v.id().equals("V2") && v.kind() == 4 && v.diameter() == 200 && v.setting() == 2.5
                && v.minorLoss() == 0.3, "valve V2");
        InpValve w = FluidNetwork.inpValveReadF32(valves, 0).orElseThrow();
        check(w.kind() == 0 && w.setting() == 40f && w.node2().equals("B"), "valve V1 f32");
        Optional<InpValve> none = FluidNetwork.inpValveRead("[VALVES]\nV A B 1 PRV 3", 1);
        check(none.isEmpty(), "valve absent");
        rejects(() -> FluidNetwork.inpValveRead("[VALVES]\nV A B 1 PRV", 0), "valve short row");
        System.out.println("ControlsInpTest ok");
    }
}
