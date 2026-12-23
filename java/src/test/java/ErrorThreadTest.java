import com.ricemath.fluidnetwork.ErrorKind;
import com.ricemath.fluidnetwork.FluidNetwork;
import com.ricemath.fluidnetwork.FluidNetworkException;
import java.util.concurrent.atomic.AtomicReference;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;

/** Checks the error path and calls from 4 threads. */
public final class ErrorThreadTest {
    private ErrorThreadTest() {
    }

    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("missing-platform")) {
            Class.forName("com.ricemath.fluidnetwork.Native");
            System.setProperty("os.name", "missing-os");
            System.setProperty("os.arch", "missing-arch");
            try {
                FluidNetwork.version();
                throw new AssertionError("an absent platform was loaded");
            } catch (UnsatisfiedLinkError error) {
                if (!error.getMessage().contains("missing-os-missing-arch")
                        || !error.getMessage().contains("ricemath.fluid-network.lib")) {
                    throw new AssertionError("platform or property missing: " + error);
                }
            }
            System.out.println("MissingPlatformTest ok");
            return;
        }
        try {
            FluidNetwork.workLen(Long.MAX_VALUE, Long.MAX_VALUE);
            throw new AssertionError("an overflowing count was accepted");
        } catch (FluidNetworkException error) {
            if (error.kind() == ErrorKind.UNKNOWN_ERROR || error.getMessage().isEmpty()) {
                throw new AssertionError("the error does not name its kind: " + error);
            }
        }
        try {
            FluidNetwork.hazenWilliamsResistance(1000, 0.3, -1);
            throw new AssertionError("a negative coefficient was accepted");
        } catch (FluidNetworkException error) {
            if (error.kind() != ErrorKind.INVALID_INPUT || !error.field().equals("c")
                    || error.reason().isEmpty() || !error.getMessage().contains("INVALID_INPUT in c")) {
                throw new AssertionError("native error fields were lost: " + error);
            }
        }
        double[] first = FluidNetwork.hazenWilliamsLoss(0.3, 1000, 0.3, 130);
        if (first[0] <= 0) {
            throw new AssertionError("the process went on, but the result is wrong");
        }
        AtomicReference<Throwable> fault = new AtomicReference<>();
        Thread[] threads = new Thread[4];
        for (int t = 0; t < threads.length; t++) {
            threads[t] = new Thread(() -> {
                try {
                    for (int i = 0; i < 2000; i++) {
                        double[] again = FluidNetwork.hazenWilliamsLoss(0.3, 1000, 0.3, 130);
                        if (again[0] != first[0] || again[1] != first[1]) {
                            throw new AssertionError("a thread got a different result");
                        }
                    }
                } catch (Throwable error) {
                    fault.set(error);
                }
            });
            threads[t].start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        if (fault.get() != null) {
            throw new AssertionError(fault.get());
        }
        if (args.length == 1 && args[0].equals("packed")) {
            Path root = Path.of(System.getProperty("java.io.tmpdir"));
            try (var paths = Files.list(root)) {
                var folders = paths.filter(path -> path.getFileName().toString()
                        .startsWith("ricemath-fluid-network-")).toList();
                if (folders.size() != 1) {
                    throw new AssertionError("expected one private native directory: " + folders);
                }
                Path folder = folders.get(0);
                if (Files.getFileStore(folder).supportsFileAttributeView("posix")
                        && !Files.getPosixFilePermissions(folder)
                                .equals(PosixFilePermissions.fromString("rwx------"))) {
                    throw new AssertionError("native directory is not private");
                }
                try (var files = Files.list(folder)) {
                    if (files.filter(Files::isRegularFile).count() != 1) {
                        throw new AssertionError("native directory must contain one library");
                    }
                }
            }
            System.out.println("PackedDirectoryTest ok");
        }
        System.out.println("ErrorThreadTest ok");
    }
}
