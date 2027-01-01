package org.touchhle.android;

/** Executable state-machine tests: no Android classes, devices, or mock player. */
public final class MoviePlaybackSessionTest {
    private static int passed;
    private static int failed;

    private static void equal(Object expected, Object actual) {
        if (!expected.equals(actual)) throw new AssertionError("expected=" + expected + " actual=" + actual);
    }

    private static void test(String name, Runnable body) {
        try { body.run(); passed++; System.out.println("PASS " + name); }
        catch (AssertionError error) { failed++; System.out.println("FAIL " + name + ": " + error.getMessage()); }
    }

    public static void main(String[] args) {
        test("initial preparation starts once without seeking", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(true);
            session.prepared();
            equal(-1, session.takePlaybackAction());
            equal(-2, session.takePlaybackAction());
        });
        test("preparation in background cannot start", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(false);
            session.prepared();
            equal(-2, session.takePlaybackAction());
            equal(false, session.canAcceptSkip());
            session.enterForeground();
            equal(-1, session.takePlaybackAction());
        });
        test("pause resume with retained surface does not seek or complete", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(true);
            session.prepared(); session.takePlaybackAction();
            session.pauseForBackground(5300);
            equal(-2, session.takePlaybackAction());
            session.enterForeground();
            equal(-1, session.takePlaybackAction());
            equal(true, session.canAcceptSkip());
        });
        test("lost surface restores saved position only after preparation", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(true);
            session.prepared(); session.takePlaybackAction();
            session.pauseForBackground(5300); session.surfaceLost(); session.enterForeground();
            equal(-2, session.takePlaybackAction());
            session.prepared();
            equal(5300, session.takePlaybackAction());
            equal(-2, session.takePlaybackAction());
        });
        test("repeated background events cannot replace saved progress with unavailable zero", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(true);
            session.prepared(); session.takePlaybackAction();
            session.pauseForBackground(9100); session.surfaceLost(); session.pauseForBackground(-1);
            session.prepared();
            equal(-2, session.takePlaybackAction());
            session.enterForeground();
            equal(9100, session.takePlaybackAction());
        });
        test("finish sends at most one completion and blocks later restart", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(true);
            equal(true, session.finishIfCurrent(session));
            equal(false, session.finishIfCurrent(session));
            session.prepared(); session.enterForeground();
            equal(-2, session.takePlaybackAction());
            equal(false, session.canAcceptSkip());
        });
        test("old session callback cannot finish replacement", () -> {
            MoviePlaybackSession old = new MoviePlaybackSession(true);
            MoviePlaybackSession current = new MoviePlaybackSession(true);
            equal(false, old.finishIfCurrent(current));
            current.prepared();
            equal(-1, current.takePlaybackAction());
            equal(true, current.finishIfCurrent(current));
        });
        test("cold process session starts at beginning", () -> {
            MoviePlaybackSession old = new MoviePlaybackSession(true);
            old.prepared(); old.pauseForBackground(15000);
            MoviePlaybackSession cold = new MoviePlaybackSession(true);
            cold.prepared();
            equal(-1, cold.takePlaybackAction());
        });
        test("duplicate foreground signal does not restart playback", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(true);
            session.prepared(); session.takePlaybackAction(); session.enterForeground();
            equal(-2, session.takePlaybackAction());
        });
        test("surface loss rejects late completion from released player", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(true);
            Object oldPlayer = new Object();
            equal(true, session.prepared(oldPlayer)); session.takePlaybackAction();
            session.pauseForBackground(19000); session.surfaceLost();
            equal(false, session.acceptsCompletionFrom(oldPlayer));
            Object currentPlayer = new Object();
            equal(true, session.prepared(currentPlayer)); session.enterForeground();
            equal(19000, session.takePlaybackAction());
            equal(false, session.acceptsCompletionFrom(oldPlayer));
            equal(true, session.acceptsCompletionFrom(currentPlayer));
        });
        test("released player cannot report errors or reclaim current session", () -> {
            MoviePlaybackSession session = new MoviePlaybackSession(true);
            Object oldPlayer = new Object();
            equal(true, session.prepared(oldPlayer)); session.surfaceLost();
            equal(false, session.acceptsErrorFrom(oldPlayer));
            equal(false, session.prepared(oldPlayer));
            Object currentPlayer = new Object();
            equal(true, session.acceptsErrorFrom(currentPlayer));
            equal(true, session.prepared(currentPlayer));
            equal(false, session.acceptsErrorFrom(oldPlayer));
            equal(true, session.acceptsErrorFrom(currentPlayer));
        });
        System.out.println(passed + " passed, " + failed + " failed");
        if (failed != 0) throw new AssertionError("Movie lifecycle regression tests failed");
    }
}
