import com.ricemath.fortranio.Fortranio;
import java.util.concurrent.atomic.AtomicInteger;

/** Four threads call the library at the same time. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the test.
     *
     * @param args unused
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        AtomicInteger bad = new AtomicInteger();
        Thread[] threads = new Thread[4];
        for (int t = 0; t < threads.length; t++) {
            final int id = t;
            threads[t] = new Thread(() -> {
                for (int k = 0; k < 500; k++) {
                    double want = id * 1000 + k + 0.5;
                    if (Fortranio.parseRealFree(Double.toString(want)) != want) {
                        bad.incrementAndGet();
                    }
                    try (Fortranio.Format f = Fortranio.Format.parse("(F10.2)")) {
                        String s = f.write(com.ricemath.fortranio.Value.real8(want));
                        if (Double.parseDouble(s.trim()) != want) {
                            bad.incrementAndGet();
                        }
                    }
                }
            });
            threads[t].start();
        }
        for (Thread t : threads) {
            t.join();
        }
        Check.eq(bad.get(), 0, "wrong results from threads");
        Check.done("ThreadTest");
    }
}
