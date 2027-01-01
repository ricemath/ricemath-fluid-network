import com.ricemath.fluidnetwork.FluidNetwork;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Element;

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

    private static void documentedGaps() throws Exception {
        // Given the nine documented omissions, when coverage is checked, then each has the same
        // technical reason in the shared table and README and none remains in the Java gap list.
        String readme = Files.readString(Path.of("java/README.md"));
        String coverage = Files.readString(Path.of("docs/language-coverage.md"));
        Set<String> gaps = new HashSet<>(Files.readAllLines(Path.of("tools/language_gaps/java.txt")));
        for (String name : List.of("check_slices", "eps_run", "eps_run_curve_euler",
                "eps_run_curve_trap", "gga_solve", "inp_convert_si", "inp_read", "inp_write",
                "ldlt_solve")) {
            Matcher reason = Pattern.compile("(?m)^- `" + name + "`: (.+)$").matcher(readme);
            if (!reason.find()) {
                throw new AssertionError("no Java technical reason for " + name);
            }
            String row = "| java | " + name + " | " + reason.group(1) + " |";
            if (coverage.lines().filter(row::equals).count() != 1) {
                throw new AssertionError("expected one shared coverage row: " + row);
            }
            if (gaps.contains(name)) {
                throw new AssertionError("documented function remains in Java gap list: " + name);
            }
        }
        System.out.println("DocumentedGapsTest ok: 9 functions");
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

    private static void mavenMetadata() throws Exception {
        DocumentBuilderFactory factory = DocumentBuilderFactory.newInstance();
        factory.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true);
        factory.setNamespaceAware(true);
        Element pom = factory.newDocumentBuilder().parse("java/pom.xml").getDocumentElement();
        for (String field : List.of("modelVersion", "groupId", "artifactId", "version", "name",
                "description", "url", "licenses", "developers", "scm")) {
            if (pom.getElementsByTagNameNS("*", field).getLength() == 0
                    || pom.getElementsByTagNameNS("*", field).item(0).getTextContent().isBlank()) {
                throw new AssertionError("missing Maven field " + field);
            }
        }
        String version = pom.getElementsByTagNameNS("*", "version").item(0).getTextContent();
        Matcher cargo = Pattern.compile("(?m)^version = \"([^\"]+)\"")
                .matcher(Files.readString(Path.of("Cargo.toml")));
        if (!cargo.find() || !cargo.group(1).equals(version)) {
            throw new AssertionError("Maven and Cargo versions differ");
        }
        if (!pom.getElementsByTagNameNS("*", "groupId").item(0).getTextContent().equals("com.ricemath")
                || !pom.getElementsByTagNameNS("*", "artifactId").item(0).getTextContent()
                        .equals("ricemath-fluid-network")
                || pom.getElementsByTagNameNS("*", "dependency").getLength() != 0) {
            throw new AssertionError("Maven coordinates or dependencies differ");
        }
        Set<String> licenses = new HashSet<>();
        var nodes = pom.getElementsByTagNameNS("*", "license");
        for (int i = 0; i < nodes.getLength(); i++) {
            Element license = (Element) nodes.item(i);
            licenses.add(license.getElementsByTagNameNS("*", "name").item(0).getTextContent());
            if (license.getElementsByTagNameNS("*", "url").getLength() != 1) {
                throw new AssertionError("license URL missing");
            }
        }
        if (!licenses.equals(Set.of("MIT", "Apache-2.0"))) {
            throw new AssertionError("Maven licenses differ");
        }
        Element scm = (Element) pom.getElementsByTagNameNS("*", "scm").item(0);
        for (String field : List.of("connection", "developerConnection", "url")) {
            if (scm.getElementsByTagNameNS("*", field).getLength() != 1) {
                throw new AssertionError("missing SCM field " + field);
            }
        }
        String text = Files.readString(Path.of("java/pom.xml"));
        if (!text.contains("maven-source-plugin") || !text.contains("<goal>jar-no-fork</goal>")
                || !text.contains("maven-javadoc-plugin") || !text.contains("<goal>jar</goal>")) {
            throw new AssertionError("source or javadoc jar missing");
        }
        System.out.println("MavenMetadataTest ok");
    }

    public static void main(String[] args) throws Exception {
        documentedGaps();
        mavenMetadata();
        MeasuredTest.run();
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
