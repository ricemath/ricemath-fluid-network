import com.ricemath.fluidnetwork.FluidNetwork;
import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor a named reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String camel(String name) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char ch : name.toCharArray()) {
            if (ch == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(ch) : ch);
                up = false;
            }
        }
        return out.toString();
    }

    private static Set<String> listed(String readme) {
        Set<String> names = new HashSet<>();
        boolean in = false;
        for (String line : readme.split("\n")) {
            if (line.startsWith("## ")) {
                in = line.equals("## Functions that cannot be called");
                continue;
            }
            Matcher m = Pattern.compile("^- `([a-z0-9_]+)`: (\\S.*)$").matcher(line);
            if (in && m.matches()) {
                names.add(m.group(1));
            }
        }
        return names;
    }

    private static boolean hasMethod(String name, boolean wantFloat) {
        for (Method method : FluidNetwork.class.getMethods()) {
            if (!method.getName().equals(name)) {
                continue;
            }
            if (!wantFloat) {
                return true;
            }
            for (Class<?> type : method.getParameterTypes()) {
                if (type == float.class || type == float[].class) {
                    return true;
                }
            }
        }
        return false;
    }

    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_fluidnetwork.h"));
        Set<String> reasons = listed(Files.readString(Path.of("java/README.md")));
        Pattern call = Pattern.compile("rm_fluidnetwork_([a-z0-9_]+)\\((.*)");
        Pattern floatInput = Pattern.compile("const\\s+float\\s*[*(]|\\bfloat\\s+[a-z_0-9]+\\s*[,)]");
        List<String> missing = new ArrayList<>();
        int seen = 0;
        for (String line : header.split("\n")) {
            Matcher m = call.matcher(line);
            if (!m.find() || line.startsWith("#")) {
                continue;
            }
            seen++;
            String name = m.group(1);
            boolean single = name.endsWith("_f32");
            String base = single ? name.substring(0, name.length() - 4) : name;
            if (reasons.contains(base)) {
                continue;
            }
            boolean ok;
            if (single) {
                boolean real = floatInput.matcher(m.group(2)).find();
                ok = real ? hasMethod(camel(base), true) : hasMethod(camel(base) + "F32", false);
            } else {
                ok = hasMethod(camel(base), false);
            }
            if (!ok) {
                missing.add(name);
            }
        }
        if (seen < 100) {
            throw new AssertionError("the header scan found only " + seen + " functions");
        }
        if (!missing.isEmpty()) {
            throw new AssertionError("no Java method and no reason in java/README.md for: " + missing);
        }
        System.out.println("CoverageTest ok: " + seen + " functions");
    }
}
