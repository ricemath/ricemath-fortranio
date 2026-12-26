import java.nio.file.Path;

/** Small helpers shared by the test programs. */
final class Check {
    private Check() {
    }

    static int failures;

    static void ok(boolean cond, String what) {
        if (!cond) {
            failures++;
            System.err.println("FAIL: " + what);
        }
    }

    static void eq(Object got, Object want, String what) {
        ok(java.util.Objects.equals(got, want), what + ": got " + got + ", want " + want);
    }

    static void done(String name) {
        if (failures > 0) {
            System.err.println(name + ": " + failures + " failure(s)");
            System.exit(1);
        }
        System.out.println(name + ": ok");
    }

    static Path repoRoot() {
        Path p = Path.of(System.getProperty("user.dir")).toAbsolutePath();
        while (p != null && !java.nio.file.Files.exists(p.resolve("tests/data/VERSION"))) {
            p = p.getParent();
        }
        if (p == null) {
            throw new IllegalStateException("run from inside the repository");
        }
        return p;
    }

    static double bits8(String hex) {
        return Double.longBitsToDouble(Long.parseUnsignedLong(hex, 16));
    }

    static float bits4(String hex) {
        return Float.intBitsToFloat(Integer.parseUnsignedInt(hex, 16));
    }
}
