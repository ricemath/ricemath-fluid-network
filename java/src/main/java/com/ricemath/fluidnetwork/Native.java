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
import java.util.ArrayList;
import java.util.List;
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
        throw new UnsatisfiedLinkError("cannot load " + fileName() + "; set the system property " + PROPERTY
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

    private static SymbolLookup tryPacked(List<String> faults) {
        try (InputStream stream = Native.class.getResourceAsStream("/native/" + fileName())) {
            if (stream == null) {
                return null;
            }
            Path temporary = Files.createTempFile("ricemath-fluid-network", fileName());
            temporary.toFile().deleteOnExit();
            Files.copy(stream, temporary, StandardCopyOption.REPLACE_EXISTING);
            return tryPath(temporary, faults);
        } catch (IOException error) {
            faults.add("packed library: " + error.getMessage());
            return null;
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
