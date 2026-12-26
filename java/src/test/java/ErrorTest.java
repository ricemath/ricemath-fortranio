import com.ricemath.fortranio.Blanks;
import com.ricemath.fortranio.Endian;
import com.ricemath.fortranio.ErrorKind;
import com.ricemath.fortranio.Fortranio;
import com.ricemath.fortranio.FortranioException;

/** Input that the C library rejects gives a Java exception; the process goes on. */
public final class ErrorTest {
    private ErrorTest() {
    }

    /**
     * Runs the test.
     *
     * @param args unused
     */
    public static void main(String[] args) {
        try {
            Fortranio.parseRealFree("abc");
            Check.ok(false, "parseRealFree(abc) must throw");
        } catch (FortranioException e) {
            Check.eq(e.kind(), ErrorKind.INVALID_INPUT, "kind");
            Check.eq(e.arg(), "text", "arg");
            Check.ok(!e.reason().isEmpty(), "reason");
            Check.eq(e.position(), 0L, "position");
        }
        try {
            Fortranio.parseIntField("99999999999999999999", 20, Blanks.NULL);
            Check.ok(false, "overflow must throw");
        } catch (FortranioException e) {
            Check.eq(e.kind(), ErrorKind.OVERFLOW, "overflow kind");
        }
        try {
            new Fortranio.RecordReader(new byte[] {1, 2, 3}, 5, Endian.LITTLE);
            Check.ok(false, "bad marker must throw");
        } catch (FortranioException e) {
            Check.ok(e.kind() != ErrorKind.INTERNAL, "bad marker kind " + e.kind());
        }
        try {
            Fortranio.Format.parse("(I5");
            Check.ok(false, "bad format must throw");
        } catch (FortranioException e) {
            Check.eq(e.kind(), ErrorKind.INVALID_INPUT, "format kind");
        }
        Check.eq(Fortranio.parseRealFree("2.5"), 2.5, "the process goes on");
        Check.done("ErrorTest");
    }
}
