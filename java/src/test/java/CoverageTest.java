import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Every function of the C header has a Java method, or a named reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String lowerCamel(String name) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char c : name.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return b.toString();
    }

    /**
     * Runs the test.
     *
     * @param args unused
     * @throws Exception on a test fault
     */
    public static void main(String[] args) throws Exception {
        Path root = Check.repoRoot();
        String header = Files.readString(root.resolve("capi/include/ricemath_fortranio.h"));
        Matcher m = Pattern.compile("(?m)^(?:int32_t|void) rm_fortranio_(\\w+)\\(").matcher(header);
        List<String> functions = new ArrayList<>();
        while (m.find()) {
            functions.add(m.group(1));
        }
        Check.ok(functions.size() >= 28, "functions in the header: " + functions.size());
        String readme = Files.readString(root.resolve("java/README.md"));
        // C function (without prefix) -> Java method that calls it.
        Map<String, String> renamed = Map.ofEntries(
            Map.entry("format_parse", "Format.parse"), Map.entry("format_free", "Format.close"),
            Map.entry("format_read", "Format.read"), Map.entry("format_write", "Format.write"),
            Map.entry("records_new", "RecordReader"), Map.entry("records_free", "RecordReader.close"),
            Map.entry("records_next", "RecordReader.next"), Map.entry("writer_new", "RecordWriter"),
            Map.entry("writer_free", "RecordWriter.close"), Map.entry("writer_write", "RecordWriter.write"),
            Map.entry("writer_bytes", "RecordWriter.bytes"), Map.entry("compare_arrays_f32", "compareArrays"));
        Class<?> cls = Class.forName("com.ricemath.fortranio.Fortranio");
        for (String f : functions) {
            String java = renamed.get(f);
            boolean found;
            if (java == null) {
                String want = lowerCamel(f);
                found = false;
                for (var method : cls.getMethods()) {
                    found |= method.getName().equals(want);
                }
            } else {
                String[] parts = java.split("\\.");
                found = false;
                for (Class<?> inner : cls.getClasses()) {
                    if (inner.getSimpleName().equals(parts[0])) {
                        if (parts.length == 1) {
                            found = true;
                        }
                        for (var method : inner.getMethods()) {
                            found |= parts.length > 1 && method.getName().equals(parts[1]);
                        }
                    }
                }
                if (parts.length == 1 || java.equals("compareArrays")) {
                    for (var method : cls.getMethods()) {
                        found |= method.getName().equals(java);
                    }
                }
            }
            boolean named = readme.contains("`rm_fortranio_" + f + "`");
            Check.ok(found || named, "no Java method and no reason in java/README.md for rm_fortranio_" + f);
            Check.ok(!found || named, "rm_fortranio_" + f + " is not named in java/README.md");
        }
        Check.done("CoverageTest");
    }
}
