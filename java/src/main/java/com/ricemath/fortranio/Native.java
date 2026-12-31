package com.ricemath.fortranio;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;

/** Loads the C library and calls it. Each call uses its own confined arena. */
@SuppressWarnings("restricted")
final class Native {
    /** Size of the C error detail struct. */
    static final long DETAIL_SIZE = 176;
    /** Size of the C value struct. */
    static final long VALUE_SIZE = 48;
    /** Size of the C compare options struct. */
    static final long OPTIONS_SIZE = 32;

    static final String PROPERTY = "ricemath.fortranio.lib";
    static final String ENVIRONMENT = "RICEMATH_FORTRANIO_LIB";

    private static final int LENGTH_STATUS = 2;
    private static volatile Map<String, MethodHandle> table;

    private Native() {
    }

    /** Function name, then argument letters: P pointer, J 64-bit, I 32-bit, D double, F float. */
    private static final String[][] SIGNATURES = {
        {"rm_fortranio_parse_real_free", "PJPP"},
        {"rm_fortranio_parse_real_free_f32", "PJPP"},
        {"rm_fortranio_parse_real_field", "PJJJIIPP"},
        {"rm_fortranio_parse_real_field_f32", "PJJJIIPP"},
        {"rm_fortranio_parse_int_field", "PJJIPP"},
        {"rm_fortranio_parse_radix_field", "PJJIIPP"},
        {"rm_fortranio_parse_logical_field", "PJJPP"},
        {"rm_fortranio_digits_fixed", "DJPJPP"},
        {"rm_fortranio_digits_exp", "DJPJPPP"},
        {"rm_fortranio_expand_tabs", "PJPJPP"},
        {"rm_fortranio_trim", "PJPJPP"},
        {"rm_fortranio_format_parse", "PJPP"},
        {"rm_fortranio_format_free", "P", "void"},
        {"rm_fortranio_format_read", "PPJPJP"},
        {"rm_fortranio_format_write", "PPJPJPP"},
        {"rm_fortranio_list_read", "PJIPJPP"},
        {"rm_fortranio_list_write", "PJJPJPP"},
        {"rm_fortranio_records_new", "PJIIPP"},
        {"rm_fortranio_records_free", "P", "void"},
        {"rm_fortranio_records_next", "PPJPPP"},
        {"rm_fortranio_writer_new", "IIPP"},
        {"rm_fortranio_writer_free", "P", "void"},
        {"rm_fortranio_writer_write", "PPJP"},
        {"rm_fortranio_writer_bytes", "PPJPP"},
        {"rm_fortranio_compare_text", "PJPJPPJPPP"},
        {"rm_fortranio_compare_arrays", "PPJPJPPJPPP"},
        {"rm_fortranio_compare_arrays_f32", "PPJPJPPJPPP"},
        {"rm_fortranio_replay_report", "PJDDPJPPP"},
    };

    private static MemoryLayout layout(char c) {
        return switch (c) {
            case 'P' -> ADDRESS;
            case 'J' -> JAVA_LONG;
            case 'I' -> JAVA_INT;
            case 'D' -> JAVA_DOUBLE;
            case 'F' -> JAVA_FLOAT;
            default -> throw new IllegalArgumentException("bad signature letter " + c);
        };
    }

    private static String osName() {
        String os = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
        if (os.contains("win")) {
            return "windows";
        }
        if (os.contains("mac") || os.contains("darwin")) {
            return "macos";
        }
        return "linux";
    }

    private static String archName() {
        String arch = System.getProperty("os.arch", "").toLowerCase(java.util.Locale.ROOT);
        if (arch.equals("aarch64") || arch.equals("arm64")) {
            return "aarch64";
        }
        if (arch.equals("amd64") || arch.equals("x86_64") || arch.equals("x64")) {
            return "x86_64";
        }
        return arch;
    }

    private static String libraryFileName() {
        return switch (osName()) {
            case "windows" -> "ricemath_fortranio_capi.dll";
            case "macos" -> "libricemath_fortranio_capi.dylib";
            default -> "libricemath_fortranio_capi.so";
        };
    }

    /** Copies the library of this platform from the jar to a private folder; null when the jar has none. */
    private static SymbolLookup fromJar(String platform, String file) {
        try (InputStream in = Native.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (in == null) {
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath_fortranio");
            Path tmp = dir.resolve(file);
            Files.copy(in, tmp);
            SymbolLookup lookup = SymbolLookup.libraryLookup(tmp, Arena.global());
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                try {
                    Files.deleteIfExists(tmp);
                    Files.deleteIfExists(dir);
                } catch (IOException e) {
                    tmp.toFile().deleteOnExit();
                    dir.toFile().deleteOnExit();
                }
            }));
            return lookup;
        } catch (IOException | IllegalArgumentException e) {
            throw new FortranioException(ErrorKind.LIBRARY, 0, PROPERTY,
                "cannot load the packed C library for " + platform + ": " + e.getMessage());
        }
    }

    private static SymbolLookup openLibrary() {
        String file = libraryFileName();
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(ENVIRONMENT);
        }
        if (path != null && !path.isEmpty()) {
            return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
        }
        String platform = osName() + "-" + archName();
        SymbolLookup packed = fromJar(platform, file);
        if (packed != null) {
            return packed;
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw new FortranioException(ErrorKind.LIBRARY, 0, PROPERTY,
                "the jar holds no C library for the platform " + platform + "; set the system property " + PROPERTY
                + " or the environment variable " + ENVIRONMENT + " to the file " + file);
        }
    }

    private static Map<String, MethodHandle> table() {
        Map<String, MethodHandle> t = table;
        if (t == null) {
            synchronized (Native.class) {
                t = table;
                if (t == null) {
                    SymbolLookup lookup = openLibrary();
                    Linker linker = Linker.nativeLinker();
                    Map<String, MethodHandle> m = new HashMap<>();
                    for (String[] s : SIGNATURES) {
                        MemoryLayout[] args = new MemoryLayout[s[1].length()];
                        for (int k = 0; k < args.length; k++) {
                            args[k] = layout(s[1].charAt(k));
                        }
                        FunctionDescriptor fd = s.length > 2 ? FunctionDescriptor.ofVoid(args)
                            : FunctionDescriptor.of(JAVA_INT, args);
                        MemorySegment sym = lookup.find(s[0]).orElseThrow(() -> new FortranioException(
                            ErrorKind.LIBRARY, 0, PROPERTY, "symbol " + s[0] + " not found in the C library"));
                        m.put(s[0], linker.downcallHandle(sym, fd));
                    }
                    t = Map.copyOf(m);
                    table = t;
                }
            }
        }
        return t;
    }

    /**
     * Calls a C function.
     *
     * @param name the C name
     * @param args the arguments
     * @return the status; 0 for a void function
     */
    static int call(String name, Object... args) {
        MethodHandle h = table().get(name);
        try {
            Object r = h.invokeWithArguments(args);
            return r == null ? 0 : (Integer) r;
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    /**
     * Calls a C function that fills the detail struct, and throws on a non-zero status.
     *
     * @param name the C name
     * @param detail the detail segment, the last argument of the call
     * @param args the arguments before the detail
     */
    static void callChecked(String name, MemorySegment detail, Object... args) {
        Object[] all = java.util.Arrays.copyOf(args, args.length + 1);
        all[args.length] = detail;
        check(call(name, all), detail);
    }

    static void check(int status, MemorySegment detail) {
        if (status != 0) {
            throw error(status, detail);
        }
    }

    private static FortranioException error(int status, MemorySegment detail) {
        long position = detail.get(JAVA_LONG, 8);
        return new FortranioException(ErrorKind.fromStatus(status), position, detail.getString(16),
            detail.getString(48));
    }

    static MemorySegment bytes(Arena arena, byte[] b) {
        MemorySegment seg = arena.allocate(b.length + 1L);
        MemorySegment.copy(b, 0, seg, JAVA_BYTE, 0, b.length);
        return seg;
    }

    static byte[] utf8(String s) {
        return s.getBytes(StandardCharsets.UTF_8);
    }

    /** A call that fills a caller buffer. */
    interface OutCall {
        int run(MemorySegment out, long cap, MemorySegment needed, MemorySegment detail);
    }

    /** Runs a call with a growing buffer and returns the bytes it wrote. */
    static byte[] outBytes(Arena arena, OutCall c) {
        return outBytes(arena, false, c);
    }

    /** Runs a call with a growing buffer; when {@code nul} is true the count includes a zero end byte. */
    static byte[] outBytes(Arena arena, boolean nul, OutCall c) {
        long cap = 1024;
        for (int attempt = 0;; attempt++) {
            MemorySegment out = arena.allocate(cap);
            MemorySegment needed = arena.allocate(8);
            MemorySegment detail = arena.allocate(DETAIL_SIZE);
            int st = c.run(out, cap, needed, detail);
            long need = needed.get(JAVA_LONG, 0);
            if (st == LENGTH_STATUS && attempt == 0 && need > cap) {
                cap = need + 1;
                continue;
            }
            check(st, detail);
            return out.asSlice(0, nul && need > 0 ? need - 1 : need).toArray(JAVA_BYTE);
        }
    }

    static String outText(Arena arena, OutCall c) {
        return new String(outBytes(arena, true, c), StandardCharsets.UTF_8);
    }

    /** Wraps a handle address so that it outlives the arena that received it. */
    static MemorySegment handle(MemorySegment cell) {
        return cell.get(ADDRESS, 0);
    }

}
