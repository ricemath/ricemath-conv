package com.ricemath.conv;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;

/** Internal FFM transport. */
final class Native {
    private Native() {}
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    // The reviewed FFM boundary loads this header ABI and reads its static NUL-terminated strings.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        if (ValueLayout.ADDRESS.byteSize() != 8)
            throw new UnsupportedOperationException("The Java binding requires a 64-bit C size_t ABI");
        String file = System.mapLibraryName("ricemath_conv_capi");
        String property = System.getProperty("ricemath.conv.lib");
        String environment = System.getenv("RICEMATH_CONV_LIB");
        List<Throwable> failures = new ArrayList<>();
        for (String candidate : new String[]{property, environment}) {
            if (candidate == null || candidate.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(candidate), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + file;
        try (InputStream input = Native.class.getResourceAsStream(resource)) {
            if (input != null) {
                Path folder = Files.createTempDirectory("ricemath-conv-");
                Path copy = folder.resolve(file);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    try { Files.deleteIfExists(copy); Files.deleteIfExists(folder); }
                    catch (IOException ignored) { /* best effort at exit */ }
                }));
                Files.copy(input, copy);
                return SymbolLookup.libraryLookup(copy, Arena.global());
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        for (String dir : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            try { return SymbolLookup.libraryLookup(Path.of(dir, file), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + platform
            + "; set -Dricemath.conv.lib=/absolute/path/" + file
            + " or RICEMATH_CONV_LIB (jar resource " + resource + ")");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    /** Returns the jar folder name {@code <os>-<arch>} of this process. */
    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64")) arch = "x86_64";
        else if (arch.equals("arm64") || arch.equals("aarch64")) arch = "aarch64";
        return os + "-" + arch;
    }

    private static MemoryLayout layout(char c) {
        return switch (c) {
            case 'p' -> ValueLayout.ADDRESS;
            case 'l' -> ValueLayout.JAVA_LONG;
            case 'i' -> ValueLayout.JAVA_INT;
            case 'f' -> ValueLayout.JAVA_FLOAT;
            case 'd' -> ValueLayout.JAVA_DOUBLE;
            default -> throw new IllegalArgumentException("Unknown ABI type " + c);
        };
    }

    // The reviewed FFM boundary loads this header ABI and reads its static NUL-terminated strings.
    @SuppressWarnings("restricted")
    static Object invoke(String name, String signature, char result, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> {
            MemoryLayout[] parameters = signature.chars().mapToObj(c -> layout((char)c))
                .toArray(MemoryLayout[]::new);
            return LINKER.downcallHandle(LIBRARY.find(key).orElseThrow(),
                FunctionDescriptor.of(layout(result), parameters));
        });
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("Native invocation " + name, e); }
    }

    static MemorySegment array(Arena arena, Object value) {
        MemorySegment source = heap(value);
        MemorySegment target = arena.allocate(Math.max(8, source.byteSize()), 8);
        MemorySegment.copy(source, 0, target, 0, source.byteSize());
        return target;
    }

    static MemorySegment heap(Object value) {
        if (value instanceof double[] a) return MemorySegment.ofArray(a);
        if (value instanceof float[] a) return MemorySegment.ofArray(a);
        if (value instanceof long[] a) return MemorySegment.ofArray(a);
        throw new IllegalArgumentException("Expected a non-null primitive array");
    }

    static void copy(MemorySegment source, Object destination) {
        MemorySegment target = heap(destination);
        MemorySegment.copy(source, 0, target, 0, target.byteSize());
    }

    static void check(int status, MemorySegment d) {
        if (status == 0) return;
        throw new ConvException(new ConvException.Detail(d.get(ValueLayout.JAVA_INT, 0),
            d.get(ValueLayout.JAVA_INT, 4), d.get(ValueLayout.JAVA_LONG, 8),
            d.get(ValueLayout.JAVA_LONG, 16), d.get(ValueLayout.JAVA_LONG, 24),
            d.get(ValueLayout.JAVA_DOUBLE, 32), d.get(ValueLayout.JAVA_DOUBLE, 40),
            d.asSlice(48, 32).getString(0), d.asSlice(80, 128).getString(0)));
    }
}
