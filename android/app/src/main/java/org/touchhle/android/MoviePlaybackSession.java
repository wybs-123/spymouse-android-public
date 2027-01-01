/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */
package org.touchhle.android;

import java.util.Collections;
import java.util.IdentityHashMap;
import java.util.Set;

/** In-process video lifecycle state; independent of Android for behavior tests. */
final class MoviePlaybackSession {
    static final int NO_ACTION = -2;
    static final int START_WITHOUT_SEEK = -1;

    private boolean foreground;
    private boolean prepared;
    private boolean everPrepared;
    private boolean startPending = true;
    private boolean seekPending;
    private boolean finished;
    private int positionMs;
    private Object preparedPlayer;
    private final Set<Object> retiredPlayers = Collections.newSetFromMap(new IdentityHashMap<>());

    MoviePlaybackSession(boolean foreground) { this.foreground = foreground; }

    void pauseForBackground(int validPositionMs) {
        foreground = false;
        startPending = true;
        // VideoView returns zero after losing its player. The caller supplies
        // -1 when duration/state is unavailable, preserving our last position.
        if (validPositionMs >= 0) positionMs = validPositionMs;
    }

    void enterForeground() {
        if (!foreground) startPending = true;
        foreground = true;
    }

    void prepared() {
        if (everPrepared) seekPending = true;
        everPrepared = true;
        prepared = true;
        startPending = true;
    }

    boolean prepared(Object playerToken) {
        if (playerToken == null || finished || retiredPlayers.contains(playerToken)) return false;
        if (preparedPlayer != null && preparedPlayer != playerToken) retiredPlayers.add(preparedPlayer);
        preparedPlayer = playerToken;
        prepared();
        return true;
    }

    boolean acceptsCompletionFrom(Object playerToken) {
        return playerToken != null && !finished && prepared && preparedPlayer == playerToken;
    }

    boolean acceptsErrorFrom(Object playerToken) {
        return playerToken != null && !finished && !retiredPlayers.contains(playerToken)
                && (preparedPlayer == null || preparedPlayer == playerToken);
    }

    void surfaceLost() {
        if (preparedPlayer != null) retiredPlayers.add(preparedPlayer);
        preparedPlayer = null;
        prepared = false;
        startPending = true;
        seekPending = true;
    }

    /** -2: do nothing; -1: start in place; nonnegative: seek there then start. */
    int takePlaybackAction() {
        if (finished || !foreground || !prepared || !startPending) return NO_ACTION;
        startPending = false;
        int action = seekPending ? positionMs : START_WITHOUT_SEEK;
        seekPending = false;
        return action;
    }

    boolean canAcceptSkip() { return foreground && !finished; }

    boolean finishIfCurrent(MoviePlaybackSession current) {
        if (current != this || finished) return false;
        finished = true;
        return true;
    }
}
