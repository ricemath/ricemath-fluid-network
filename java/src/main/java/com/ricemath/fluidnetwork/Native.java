package com.ricemath.fluidnetwork;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

/** Finds the C library and its functions. */
final class Native {
    static final String PROPERTY = "ricemath.fluid-network.lib";
    static final String ENVIRONMENT = "RICEMATH_FLUID_NETWORK_LIB";
    static final String LIBRARY = "ricemath_fluid_network_capi";
    static final long DETAIL_SIZE = 208;

    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;

    private Native() {
    }

    static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static synchronized SymbolLookup lookup() {
        if (lookup == null) {
            lookup = load();
        }
        return lookup;
    }

    @SuppressWarnings("restricted") // Native access is required for the checked C ABI.
    private static SymbolLookup load() {
        List<String> faults = new ArrayList<>();
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            SymbolLookup found = tryPath(Path.of(property), faults);
            if (found != null) {
                return found;
            }
        }
        String environment = System.getenv(ENVIRONMENT);
        if (environment != null && !environment.isEmpty()) {
            SymbolLookup found = tryPath(Path.of(environment), faults);
            if (found != null) {
                return found;
            }
        }
        SymbolLookup packed = tryPacked(faults);
        if (packed != null) {
            return packed;
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IllegalArgumentException error) {
            faults.add("system library path: " + error.getMessage());
        }
        throw new UnsatisfiedLinkError("cannot load " + fileName() + " for " + platform() + "; set the system property " + PROPERTY
                + " or the environment variable " + ENVIRONMENT + " to the file " + fileName() + " ("
                + String.join("; ", faults) + ")");
    }

    @SuppressWarnings("restricted") // Native access is required for the checked C ABI.
    private static SymbolLookup tryPath(Path path, List<String> faults) {
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException error) {
            faults.add(path + ": " + error.getMessage());
            return null;
        }
    }

    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        if (os.startsWith("windows")) {
            os = "windows";
        } else if (os.startsWith("mac") || os.equals("darwin")) {
            os = "macos";
        } else if (os.equals("linux")) {
            os = "linux";
        }
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    @SuppressWarnings("restricted") // Native access is required for the checked C ABI.
    private static SymbolLookup tryPacked(List<String> faults) {
        String resource = "/native/" + platform() + "/" + fileName();
        Path directory = null;
        Path library = null;
        Arena arena = Arena.ofShared();
        try (InputStream stream = Native.class.getResourceAsStream(resource)) {
            if (stream == null) {
                faults.add("jar has no " + resource);
                arena.close();
                return null;
            }
            // POSIX hosts get owner-only access; other hosts use the private temp default ACL.
            directory = Files.getFileStore(Path.of(System.getProperty("java.io.tmpdir")))
                    .supportsFileAttributeView("posix")
                    ? Files.createTempDirectory("ricemath-fluid-network-",
                            PosixFilePermissions.asFileAttribute(PosixFilePermissions.fromString("rwx------")))
                    : Files.createTempDirectory("ricemath-fluid-network-");
            library = directory.resolve(fileName());
            Files.copy(stream, library, StandardCopyOption.REPLACE_EXISTING);
            SymbolLookup packed = SymbolLookup.libraryLookup(library, arena);
            Path folder = directory;
            Path file = library;
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                arena.close(); // Unload before deleting, including on Windows.
                removePacked(file, folder);
            }, "ricemath-native-cleanup"));
            return packed;
        } catch (IOException | IllegalArgumentException error) {
            arena.close();
            removePacked(library, directory);
            faults.add(resource + ": " + error.getMessage());
            return null;
        }
    }

    private static void removePacked(Path library, Path directory) {
        try {
            if (library != null) {
                Files.deleteIfExists(library);
            }
            if (directory != null) {
                Files.deleteIfExists(directory);
            }
        } catch (IOException error) {
            // A host may temporarily hold the file open; retry at VM exit.
            if (directory != null) {
                directory.toFile().deleteOnExit();
            }
            if (library != null) {
                library.toFile().deleteOnExit();
            }
        }
    }

    @SuppressWarnings("restricted") // Native access is required for the checked C ABI.
    static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(name, key -> {
            MemorySegment address = lookup().find(key).orElseThrow(
                    () -> new UnsatisfiedLinkError("the library " + fileName() + " has no function " + key));
            return LINKER.downcallHandle(address, descriptor);
        });
    }

    static Linker linker() {
        return LINKER;
    }
}
