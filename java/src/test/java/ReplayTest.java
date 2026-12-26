import com.ricemath.fortranio.Blanks;
import com.ricemath.fortranio.CompareOptions;
import com.ricemath.fortranio.Endian;
import com.ricemath.fortranio.Fortranio;
import com.ricemath.fortranio.FortranioException;
import com.ricemath.fortranio.Kind;
import com.ricemath.fortranio.Value;
import java.io.ByteArrayOutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

/** Replays the gfortran fixtures of tests/data through the Java binding. */
public final class ReplayTest {
    private static Path data;

    private ReplayTest() {
    }

    private static List<String> lines(String name) throws Exception {
        return Files.readAllLines(data.resolve(name));
    }

    private static Blanks blanks(String code) {
        return code.equals("Z") ? Blanks.ZERO : Blanks.NULL;
    }

    private static void real(boolean big, String last, String line, java.util.function.Supplier<Number> fn) {
        if (last.equals("ERR")) {
            try {
                fn.get();
                Check.ok(false, "expected error: " + line);
            } catch (FortranioException e) {
                Check.ok(e.kind() != null, line);
            }
            return;
        }
        Number n = fn.get();
        if (last.equals("NAN")) {
            Check.ok(Double.isNaN(n.doubleValue()), line);
        } else if (big) {
            Check.eq(Double.doubleToRawLongBits(n.doubleValue()), Long.parseUnsignedLong(last, 16), line);
        } else {
            Check.eq(Float.floatToRawIntBits(n.floatValue()), Integer.parseUnsignedInt(last, 16), line);
        }
    }

    private static void scalar(String last, String line, java.util.function.Supplier<Object> fn, Object want) {
        if (last.equals("ERR")) {
            try {
                fn.get();
                Check.ok(false, "expected error: " + line);
            } catch (FortranioException e) {
                Check.ok(e.kind() != null, line);
            }
        } else {
            Check.eq(fn.get(), want, line);
        }
    }

    private static void numread() throws Exception {
        int n = 0;
        for (String line : lines("numread.out")) {
            if (line.isEmpty()) {
                continue;
            }
            n++;
            String[] p = line.split("\\|", -1);
            String last = p[p.length - 1];
            switch (p[0]) {
                case "FREE" -> real(true, last, line, () -> Fortranio.parseRealFree(p[1]));
                case "FREE4" -> real(false, last, line, () -> Fortranio.parseRealFreeF32(p[1]));
                case "FIELD" -> real(true, last, line, () -> Fortranio.parseRealField(p[5], Integer.parseInt(p[3]),
                    Integer.parseInt(p[4]), Integer.parseInt(p[2]), blanks(p[1])));
                case "INT" -> scalar(last, line, () -> Fortranio.parseIntField(p[3], Integer.parseInt(p[2]),
                    blanks(p[1])), last.equals("ERR") ? null : Long.parseLong(last));
                case "RADIX" -> scalar(last, line, () -> Fortranio.parseRadixField(p[3], Integer.parseInt(p[2]),
                    Integer.parseInt(p[1]), Blanks.NULL), last.equals("ERR") ? null : Long.parseUnsignedLong(last, 16));
                case "LOGICAL" -> scalar(last, line, () -> Fortranio.parseLogicalField(p[2], Integer.parseInt(p[1])),
                    last.equals("T"));
                case "FIXED" -> Check.eq(Fortranio.digitsFixed(Check.bits8(p[1]), Integer.parseInt(p[2])),
                    p[3].endsWith(".") ? p[3].substring(0, p[3].length() - 1) : p[3], line);
                case "EXP" -> {
                    String[] me = p[3].split("E");
                    var got = Fortranio.digitsExp(Check.bits8(p[1]), Integer.parseInt(p[2]));
                    Check.eq(got.digits(), me[0].replace(".", ""), line);
                    Check.eq(got.exponent(), Integer.parseInt(me[1]), line);
                }
                default -> Check.ok(false, "unexpected numread kind: " + line);
            }
        }
        Check.ok(n > 1000, "numread lines: " + n);
    }

    private static Value decode(String item) {
        int c = item.indexOf(':');
        String tag = item.substring(0, c);
        String x = item.substring(c + 1);
        return switch (tag) {
            case "I4" -> Value.int4(Integer.parseInt(x));
            case "I8" -> Value.int8(Long.parseLong(x));
            case "R4" -> Value.real4(Check.bits4(x));
            case "R8" -> Value.real8(Check.bits8(x));
            case "L" -> Value.logical(x.equals("T"));
            case "A" -> Value.text(x);
            case "C4" -> Value.complex4(Check.bits4(x.split(":")[0]), Check.bits4(x.split(":")[1]));
            case "C8" -> Value.complex8(Check.bits8(x.split(":")[0]), Check.bits8(x.split(":")[1]));
            default -> throw new IllegalArgumentException(tag);
        };
    }

    private static Value[] spec(String s) {
        if (s.equals("NONE")) {
            return new Value[0];
        }
        String[] items = s.split(";");
        Value[] v = new Value[items.length];
        for (int k = 0; k < v.length; k++) {
            v[k] = decode(items[k]);
        }
        return v;
    }

    private static void fmtwrite() throws Exception {
        List<String> fmt = new ArrayList<>();
        List<String> spc = new ArrayList<>();
        List<List<String>> want = new ArrayList<>();
        for (String line : lines("fmtwrite.out")) {
            if (line.isEmpty()) {
                continue;
            }
            String[] p = line.split("\\|", 4);
            String text = p.length > 3 ? p[3] : "";
            if (p[2].equals("ERR")) {
                fmt.add(p[0]);
                spc.add(p[1]);
                want.add(null);
            } else if (p[2].equals("1")) {
                fmt.add(p[0]);
                spc.add(p[1]);
                want.add(new ArrayList<>(List.of(text)));
            } else {
                want.get(want.size() - 1).add(text);
            }
        }
        Check.ok(fmt.size() > 1000, "fmtwrite cases: " + fmt.size());
        for (int k = 0; k < fmt.size(); k++) {
            String what = fmt.get(k) + " | " + spc.get(k);
            if (want.get(k) == null) {
                try (Fortranio.Format f = Fortranio.Format.parse("(" + fmt.get(k) + ")")) {
                    f.write(spec(spc.get(k)));
                    Check.ok(false, "expected error: " + what);
                } catch (FortranioException e) {
                    Check.ok(e.kind() != null, what);
                }
            } else {
                try (Fortranio.Format f = Fortranio.Format.parse("(" + fmt.get(k) + ")")) {
                    String got = f.write(spec(spc.get(k)));
                    Check.eq(got, String.join("\n", want.get(k)) + "\n", what);
                }
            }
        }
    }

    private static void listout() throws Exception {
        List<String> specs = new ArrayList<>();
        List<List<String>> want = new ArrayList<>();
        for (String line : lines("listout.out")) {
            if (line.startsWith("#")) {
                specs.add(line.substring(1));
                want.add(new ArrayList<>());
            } else {
                want.get(want.size() - 1).add(line);
            }
        }
        Check.ok(specs.size() > 100, "listout cases");
        for (int k = 0; k < specs.size(); k++) {
            String got = Fortranio.listWrite(0, spec(specs.get(k)));
            String w = String.join("\n", want.get(k)) + "\n";
            Check.eq(got, w, specs.get(k));
        }
    }

    private static void unformatted() throws Exception {
        String[][] variants = {{"m4le", "4", "LITTLE"}, {"m8le", "8", "LITTLE"}, {"m4be", "4", "BIG"},
            {"m8be", "8", "BIG"}};
        for (String[] v : variants) {
            Map<String, ByteArrayOutputStream> table = new TreeMap<>();
            for (String line : lines("unfmt_" + v[0] + ".out")) {
                String[] p = line.trim().split("\\s+");
                if (p.length < 2) {
                    continue;
                }
                ByteArrayOutputStream b = table.computeIfAbsent(p[0] + " " + p[1], k -> new ByteArrayOutputStream());
                if (p.length > 2) {
                    b.writeBytes(HexFormat.of().parseHex(p[2]));
                }
            }
            byte[] file = table.get("FILE SEQ").toByteArray();
            int marker = Integer.parseInt(v[1]);
            Endian endian = Endian.valueOf(v[2]);
            List<byte[]> recs = new ArrayList<>();
            try (Fortranio.RecordReader r = new Fortranio.RecordReader(file, marker, endian)) {
                for (byte[] rec = r.next(); rec != null; rec = r.next()) {
                    recs.add(rec);
                }
            }
            Check.eq(recs.size(), 6, v[0] + " record count");
            for (int k = 0; k < recs.size(); k++) {
                Check.ok(java.util.Arrays.equals(recs.get(k), table.get("DATA S" + (k + 1)).toByteArray()),
                    v[0] + " record " + (k + 1));
            }
            byte[] again;
            try (Fortranio.RecordWriter w = new Fortranio.RecordWriter(marker, endian)) {
                for (byte[] rec : recs) {
                    w.write(rec);
                }
                again = w.bytes();
            }
            try (Fortranio.RecordReader r = new Fortranio.RecordReader(again, marker, endian)) {
                for (int k = 0; k < recs.size(); k++) {
                    Check.ok(java.util.Arrays.equals(r.next(), recs.get(k)), v[0] + " rewrite " + k);
                }
                Check.ok(r.next() == null, v[0] + " rewrite end");
            }
        }
    }

    private static void compareAndCapture() throws Exception {
        String text = Files.readString(data.resolve("compare.out"));
        Check.ok(Fortranio.compareText(text, text, new CompareOptions(0, 0, 0, true, false)).equal(), "nan equal");
        Check.ok(!Fortranio.compareText(text, text, new CompareOptions(0, 0, 0, false, false)).equal(), "nan unequal");
        Map<String, ByteArrayOutputStream> files = new TreeMap<>();
        ByteArrayOutputStream cur = null;
        for (String ln : lines("capture.out")) {
            if (ln.startsWith("FILE ")) {
                cur = new ByteArrayOutputStream();
                files.put(ln.split("\\s+")[1], cur);
            } else if (cur != null && !ln.isBlank()) {
                cur.writeBytes(HexFormat.of().parseHex(ln.trim()));
            }
        }
        Check.ok(files.containsKey("A") && files.containsKey("B"), "capture files");
        for (var e : files.entrySet()) {
            var rep = Fortranio.replayReport(e.getValue().toByteArray(), 1e-12, 1e-12);
            Check.ok(rep.equal(), "capture " + e.getKey() + ": " + rep.text());
        }
        double[] a = {1.0, 2.0, 3.0, 4.0};
        double[] b = {1.0, 2.0, 3.0, 4.0 + 1e-3};
        Check.ok(!Fortranio.compareArrays(a, b, new long[] {2, 2}, null).equal(), "arrays differ");
        Check.ok(Fortranio.compareArrays(a, b, new long[] {2, 2}, CompareOptions.tolerance(1e-2, 0)).equal(),
            "arrays within tolerance");
        float[] fa = {1f, 2f};
        Check.ok(Fortranio.compareArrays(fa, fa, new long[] {2}, null).equal(), "f32 arrays");
    }

    private static void listin() {
        var r = Fortranio.listRead("1 2 3", false, Value.expect(Kind.REAL8), Value.expect(Kind.REAL8),
            Value.expect(Kind.REAL8));
        Check.eq(r.values()[2].re(), 3.0, "list read");
        Check.ok(!r.defaulted()[0], "not defaulted");
        try (Fortranio.Format f = Fortranio.Format.parse("(F6.2/F5.0)")) {
            Value[] v = f.read("1234\n12+3", Value.expect(Kind.REAL8), Value.expect(Kind.REAL8));
            Check.eq(v[0].re(), 12.34, "format read 1");
            Check.eq(v[1].re(), 12000.0, "format read 2");
        }
        Check.eq(Fortranio.trim("ab   "), "ab", "trim");
        Check.eq(Fortranio.expandTabs("a\tb"), "a       b", "tabs");
    }

    /**
     * Runs the replay.
     *
     * @param args unused
     * @throws Exception on a test fault
     */
    public static void main(String[] args) throws Exception {
        data = Check.repoRoot().resolve("tests/data");
        numread();
        fmtwrite();
        listout();
        unformatted();
        compareAndCapture();
        listin();
        Check.done("ReplayTest");
    }
}
