/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Parts of this file are derived from SDL 2's Android project template, which
 * has a different license. Please see vendor/SDL/LICENSE.txt for details.
 */
package org.touchhle.android;

import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.view.MotionEvent;
import android.view.Gravity;
import android.view.ViewGroup;
import android.view.SurfaceHolder;
import android.widget.FrameLayout;
import android.widget.VideoView;

import org.libsdl.app.SDLActivity;

import java.io.File;

/**
 * A wrapper class over SDLActivity
 */

public class MainActivity extends SDLActivity {
    // Both SDL and the Java overlays use this API: isolate diagnostic saves,
    // extracted resources and request files without moving/deleting old data.
    @Override public File getExternalFilesDir(String type) {
        File base = super.getExternalFilesDir(type);
        if (base == null || !BuildConfig.SPY_MOUSE_HIDDEN_ROUTES) return base;
        File isolated = new File(base, "hidden-routes-v1");
        if (!isolated.isDirectory() && !isolated.mkdirs()) {
            throw new IllegalStateException("Cannot create isolated route-test storage");
        }
        return isolated;
    }
    private static final String TAG = "touchHLE";
    private static final int COMMAND_PLAY_MOVIE = COMMAND_USER + 1;
    private static final int COMMAND_STOP_MOVIE = COMMAND_USER + 2;
    private static final String MOVIE_FILE_NAME = "touchHLE_movie.mp4";
    private static final String MOVIE_PLAY_REQUEST_FILE_NAME = "touchHLE_movie_play.request";
    private static final String MOVIE_STOP_REQUEST_FILE_NAME = "touchHLE_movie_stop.request";
    private static final long MOVIE_COMMAND_POLL_INTERVAL_MS = 50;
    private static final String SPY_MOUSE_DOCUMENTS_PATH =
            "touchHLE_sandbox/com.ea.spymouse.ipad.inc/Documents";
    private static final String SPY_MOUSE_SESSION_FILE_NAME = "game.sav";

    private VideoView movieView;
    private MoviePlaybackSession movieSession;
    private File activeMovieFile;
    private boolean movieNeedsReprepare;
    private boolean activityResumed;
    private final Runnable resumeFullscreen = () -> {
        if (activityResumed && hasWindowFocus()) restoreGameFullscreen();
    };
    private GoalSidebar goalSidebar;
    private GoalPreview goalPreview;
    private android.widget.ImageView originDecoration;
    private android.app.AlertDialog offlineDialog;
    private final Handler movieCommandHandler = new Handler(Looper.getMainLooper());
    private final Runnable movieCommandPoller = new Runnable() {
        @Override
        public void run() {
            processMovieCommands();
            processOfflineCommands();
            processGoalSidebar();
            processGoalPreview();
            movieCommandHandler.postDelayed(this, MOVIE_COMMAND_POLL_INTERVAL_MS);
        }
    };

    private static native void nativeMovieFinished();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        if (BuildConfig.SPY_MOUSE_BUNDLED) {
            installBundledGameResources();
        }
        clearPreviousSpyMouseSession();
        super.onCreate(savedInstanceState);
        restoreGameFullscreen();
        clearStaleMovieCommands();
        movieCommandHandler.post(movieCommandPoller);
    }

    private void restoreGameFullscreen() {
        if (!BuildConfig.SPY_MOUSE_BUNDLED) return;
        android.view.Window window = getWindow();
        window.clearFlags(android.view.WindowManager.LayoutParams.FLAG_FORCE_NOT_FULLSCREEN);
        window.addFlags(android.view.WindowManager.LayoutParams.FLAG_FULLSCREEN);
        if (android.os.Build.VERSION.SDK_INT >= 30) window.setDecorFitsSystemWindows(false);
        if (android.os.Build.VERSION.SDK_INT >= 28) {
            android.view.WindowManager.LayoutParams attributes = window.getAttributes();
            attributes.layoutInDisplayCutoutMode =
                    android.view.WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            window.setAttributes(attributes);
        }
        window.getDecorView().setSystemUiVisibility(
                android.view.View.SYSTEM_UI_FLAG_LAYOUT_STABLE |
                android.view.View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN |
                android.view.View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION |
                android.view.View.SYSTEM_UI_FLAG_FULLSCREEN |
                android.view.View.SYSTEM_UI_FLAG_HIDE_NAVIGATION |
                android.view.View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            android.view.WindowInsetsController controller = window.getInsetsController();
            if (controller != null) {
                controller.setSystemBarsBehavior(android.view.WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                controller.hide(android.view.WindowInsets.Type.systemBars());
            }
        }
    }

    @Override public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            restoreGameFullscreen();
            scheduleResumeFullscreen();
        }
    }

    private void scheduleResumeFullscreen() {
        movieCommandHandler.removeCallbacks(resumeFullscreen);
        // Run after the OEM resume/transition window transaction, not continuously.
        movieCommandHandler.postDelayed(resumeFullscreen, 500);
    }

    private void installBundledGameResources() {
        File base = getExternalFilesDir(null);
        if (base == null) throw new IllegalStateException("Game storage unavailable");
        File apps = new File(base, "touchHLE_apps");
        if (!apps.isDirectory() && !apps.mkdirs()) {
            throw new IllegalStateException("Cannot create game resource directory");
        }
        try {
            String expected;
            try (java.io.InputStream input = getAssets().open("all-levels/source.sha256")) {
                java.io.ByteArrayOutputStream bytes = new java.io.ByteArrayOutputStream();
                byte[] buffer = new byte[256];
                int count;
                while ((count = input.read(buffer)) != -1) bytes.write(buffer, 0, count);
                expected = bytes.toString("UTF-8").trim();
            }
            File ipa = new File(apps, "iPad.ipa");
            File marker = new File(apps, ".all-levels-source");
            String installed = "";
            if (marker.isFile()) {
                try (java.io.BufferedReader reader = new java.io.BufferedReader(new java.io.FileReader(marker))) {
                    installed = reader.readLine();
                }
            }
            if (!ipa.isFile() || !expected.equals(installed)) {
                File temporary = new File(apps, "iPad.ipa.installing");
                try (java.io.InputStream input = getAssets().open("all-levels/iPad.ipa");
                     java.io.FileOutputStream output = new java.io.FileOutputStream(temporary)) {
                    byte[] buffer = new byte[65536];
                    int count;
                    while ((count = input.read(buffer)) != -1) output.write(buffer, 0, count);
                    output.getFD().sync();
                }
                android.system.Os.rename(temporary.getAbsolutePath(), ipa.getAbsolutePath());
                // Invalidate only the derived extraction cache after a source update.
                new File(apps, "SpyMouseHD.app/.touchhle-ipa-source").delete();
                try (java.io.FileOutputStream output = new java.io.FileOutputStream(marker)) {
                    output.write(expected.getBytes("UTF-8"));
                    output.getFD().sync();
                }
            }
            try (java.io.FileOutputStream output = new java.io.FileOutputStream(new File(base, "touchHLE_options.txt"))) {
                // Test-only opt-in sentinel; no system settings or save edits.
                boolean trace = BuildConfig.SPY_MOUSE_ALL_LEVELS
                        && new File(base, "enable-present-trace").isFile();
                boolean textureTrace = BuildConfig.SPY_MOUSE_ALL_LEVELS
                        && new File(base, "enable-texture-trace").isFile();
                boolean releaseHd = BuildConfig.SPY_MOUSE_BUNDLED && !BuildConfig.SPY_MOUSE_ALL_LEVELS;
                boolean worldHd = releaseHd || (BuildConfig.SPY_MOUSE_ALL_LEVELS
                        && new File(base, "enable-world06-hd").isFile());
                boolean playerHd = releaseHd || (BuildConfig.SPY_MOUSE_ALL_LEVELS
                        && new File(base, "enable-player-hd").isFile());
                boolean roomHd = releaseHd || (BuildConfig.SPY_MOUSE_ALL_LEVELS
                        && new File(base, "enable-room-hd").isFile());
                output.write(("com.ea.spymouse.ipad.inc: --landscape-left --viewport-fit --scale-hack=2 --fps-limit=60 --print-fps"
                        + (trace ? " --trace-present" : "")
                        + (textureTrace ? " --trace-textures" : "")
                        + (worldHd ? " --spymouse-world06-hd" : "")
                        + (playerHd ? " --spymouse-player-hd" : "")
                        + (roomHd ? " --spymouse-room-hd" : "") + "\n").getBytes("UTF-8"));
            }
        } catch (Exception error) {
            throw new IllegalStateException("Cannot prepare bundled game resources", error);
        }
    }

    @Override
    protected void onPause() {
        movieCommandHandler.removeCallbacks(resumeFullscreen);
        if (goalPreview != null) goalPreview.cancel();
        activityResumed = false;
        if (goalSidebar != null) goalSidebar.hideStale(true);
        VideoView view = movieView;
        MoviePlaybackSession session = movieSession;
        if (view != null && session != null) {
            int position = view.getDuration() > 0 ? view.getCurrentPosition() : -1;
            session.pauseForBackground(position);
            view.pause();
            Log.i(TAG, "Movie lifecycle: paused in place at " + position + " ms");
        }
        // Pause Java playback before SDL can block waiting for native suspension.
        super.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        activityResumed = true;
        restoreGameFullscreen();
        scheduleResumeFullscreen();
        VideoView view = movieView;
        MoviePlaybackSession session = movieSession;
        if (view != null && session != null) {
            session.enterForeground();
            if (movieNeedsReprepare && activeMovieFile != null) {
                movieNeedsReprepare = false;
                view.setVideoURI(Uri.fromFile(activeMovieFile));
            }
            applyMoviePlayback(session, view);
        }
    }

    @Override
    protected void onDestroy() {
        movieCommandHandler.removeCallbacks(resumeFullscreen);
        movieCommandHandler.removeCallbacks(movieCommandPoller);
        finishMovie(false);
        super.onDestroy();
    }

    /**
     * SPY Mouse stores the currently open scene in game.sav when iOS sends its
     * termination callback. Keeping that file makes a new Android process
     * reopen a paused level instead of showing the original startup sequence.
     * Profile progress and settings live in separate files and are retained.
     */
    private void clearPreviousSpyMouseSession() {
        File externalFilesDir = getExternalFilesDir(null);
        if (externalFilesDir == null) {
            Log.w(TAG, "External files directory is unavailable; session state was not cleared.");
            return;
        }

        File sessionFile = new File(
                new File(externalFilesDir, SPY_MOUSE_DOCUMENTS_PATH),
                SPY_MOUSE_SESSION_FILE_NAME);
        if (sessionFile.isFile() && !sessionFile.delete()) {
            Log.w(TAG, "Could not clear previous SPY Mouse session: " + sessionFile);
        }
    }

    @Override
    protected String[] getLibraries() {
        return new String[]{
            "SDL2",
            "touchHLE"
        };
    }

    @Override
    protected boolean onUnhandledMessage(int command, Object param) {
        if (command == COMMAND_PLAY_MOVIE) {
            playGuestMovie();
            return true;
        }
        if (command == COMMAND_STOP_MOVIE) {
            finishMovie(false);
            return true;
        }
        return super.onUnhandledMessage(command, param);
    }

    private void clearStaleMovieCommands() {
        File externalFilesDir = getExternalFilesDir(null);
        if (externalFilesDir == null) {
            return;
        }
        new File(externalFilesDir, MOVIE_PLAY_REQUEST_FILE_NAME).delete();
        new File(externalFilesDir, MOVIE_STOP_REQUEST_FILE_NAME).delete();
        new File(externalFilesDir, "touchHLE_origin.request").delete();
        new File(externalFilesDir, "touchHLE_offline_panel.request").delete();
        new File(externalFilesDir, "touchHLE_goals.request").delete();
        new File(externalFilesDir, "touchHLE_goals.tmp").delete();
        for (String suffix : new String[]{"request", "reply", "tmp", "reply.tmp"})
            new File(externalFilesDir, "touchHLE_preview." + suffix).delete();
    }

    private void processGoalPreview() {
        if (!activityResumed) return;
        String request = consumeOfflineRequest("touchHLE_preview.request");
        if (request == null) return;
        if (goalPreview == null) {
            goalPreview = new GoalPreview(this, (token, start, audible) -> {
                File base = getExternalFilesDir(null);
                if (base == null) return;
                File temp = new File(base, "touchHLE_preview.reply.tmp");
                try (java.io.FileOutputStream output = new java.io.FileOutputStream(temp)) {
                    output.write((token + "\t" + (start ? "start" : "cancel") + (audible ? "\tsound" : "")).getBytes(java.nio.charset.StandardCharsets.UTF_8));
                    output.getFD().sync();
                    android.system.Os.rename(temp.getAbsolutePath(), new File(base,"touchHLE_preview.reply").getAbsolutePath());
                } catch (Exception error) { Log.e(TAG,"Cannot answer goal preview",error); }
            });
            addContentView(goalPreview, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT,ViewGroup.LayoutParams.MATCH_PARENT));
        }
        if (goalSidebar != null) goalSidebar.hideStale(true);
        goalPreview.show(request);
    }

    private void processGoalSidebar() {
        File base = getExternalFilesDir(null);
        if (base != null && new File(base, "touchHLE_goals.request").isFile()) {
            String value = consumeOfflineRequest("touchHLE_goals.request");
            if (goalSidebar == null) {
                goalSidebar = new GoalSidebar(this);
                addContentView(goalSidebar, new FrameLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
            }
            goalSidebar.update(value);
        }
        if (goalSidebar != null) {
            goalSidebar.hideStale(!activityResumed || movieView != null || offlineDialog != null && offlineDialog.isShowing());
        }
    }

    private String consumeOfflineRequest(String name) {
        File base = getExternalFilesDir(null);
        if (base == null) return null;
        File file = new File(base, name);
        if (!file.isFile()) return null;
        try (java.io.BufferedReader reader = new java.io.BufferedReader(new java.io.FileReader(file))) {
            String value = reader.readLine();
            file.delete();
            return value;
        } catch (java.io.IOException e) {
            Log.e(TAG, "Cannot consume local UI request", e);
            return null;
        }
    }

    private void processOfflineCommands() {
        String origin = consumeOfflineRequest("touchHLE_origin.request");
        if (origin != null) {
            if ("hide".equals(origin)) {
                if (originDecoration != null) originDecoration.setVisibility(android.view.View.GONE);
            } else if ("show".equals(origin)) {
                if (originDecoration == null) {
                    originDecoration = new android.widget.ImageView(this);
                    originDecoration.setImageResource(R.drawable.spymouse_origin);
                    originDecoration.setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);
                    originDecoration.setClickable(false);
                    originDecoration.setFocusable(false);
                    originDecoration.setImportantForAccessibility(android.view.View.IMPORTANT_FOR_ACCESSIBILITY_NO);
                    addContentView(originDecoration, new FrameLayout.LayoutParams(1, 1));
                }
                int width = getWindow().getDecorView().getWidth();
                int height = getWindow().getDecorView().getHeight();
                float scale = Math.min(width / 1024f, height / 768f);
                FrameLayout.LayoutParams layout = new FrameLayout.LayoutParams(
                        Math.round(32 * scale), Math.round(38 * scale), Gravity.TOP | Gravity.RIGHT);
                layout.rightMargin = Math.round((width - 1024 * scale) / 2 + 12 * scale);
                layout.topMargin = Math.round((height - 768 * scale) / 2);
                originDecoration.setLayoutParams(layout);
                originDecoration.setVisibility(android.view.View.VISIBLE);
            }
        }
        String panel = consumeOfflineRequest("touchHLE_offline_panel.request");
        if (panel == null || (offlineDialog != null && offlineDialog.isShowing())) return;
        String title;
        String message;
        switch (panel) {
            case "manual":
                title = "如何进行游戏";
                message = "离线操作说明（兼容版整理）\n\n从老鼠当前位置拖动画出路线，引导它收集奶酪并走向出口。\n\n观察猫的巡逻方向，避开视线与追逐；利用关卡中的洞口、障碍和道具规划路线。\n\n遇到新的机关时，请参考关卡内的原版教学提示。可使用暂停按钮查看目标、重新开始或返回地图。\n\n测试版开放关卡入口，但不会替你写入通关成绩。";
                break;
            case "support":
                title = "支持";
                message = "这是本地离线兼容测试版，不连接原版在线支持服务。\n\n遇到问题时，请记录章节、关卡、操作顺序和出现问题的时间，并保留截图与 touchHLE_log.txt。\n\n不要清除应用数据，以免丢失本地进度。";
                break;
            case "more-games":
                title = "更多游戏";
                message = "原版的在线游戏推荐入口已停用。本版本不会打开外部网页或应用商店。";
                break;
            default: return;
        }
        offlineDialog = new android.app.AlertDialog.Builder(this)
                .setTitle(title).setMessage(message).setPositiveButton("返回游戏", null).create();
        offlineDialog.show();
        Log.i(TAG, "Offline panel displayed: " + panel);
    }

    private void processMovieCommands() {
        File externalFilesDir = getExternalFilesDir(null);
        if (externalFilesDir == null) {
            return;
        }

        File stopRequest = new File(externalFilesDir, MOVIE_STOP_REQUEST_FILE_NAME);
        if (stopRequest.isFile() && stopRequest.delete()) {
            finishMovie(false);
        }

        File playRequest = new File(externalFilesDir, MOVIE_PLAY_REQUEST_FILE_NAME);
        if (playRequest.isFile() && playRequest.delete()) {
            playGuestMovie();
        }
    }

    private void playGuestMovie() {
        File movieFile = new File(getExternalFilesDir(null), MOVIE_FILE_NAME);
        if (!movieFile.isFile()) {
            Log.e(TAG, "Movie file is missing: " + movieFile);
            nativeMovieFinished();
            return;
        }
        playMovieFile(movieFile, true);
    }

    private void playMovieFile(File movieFile, boolean notifyNative) {
        finishMovie(false);

        VideoView view = new VideoView(this);
        MoviePlaybackSession session = new MoviePlaybackSession(activityResumed);
        movieView = view;
        movieSession = session;
        activeMovieFile = movieFile;
        movieNeedsReprepare = false;
        view.setZOrderOnTop(true);
        view.setBackgroundColor(Color.BLACK);
        view.setOnPreparedListener(player -> {
            if (movieView == view && movieSession == session && session.prepared(player)) {
                movieNeedsReprepare = false;
                view.setBackgroundColor(Color.TRANSPARENT);
                applyMoviePlayback(session, view);
            }
        });
        view.setOnCompletionListener(player -> {
            if (session.acceptsCompletionFrom(player)) finishMovieSession(session, view, notifyNative);
        });
        view.setOnErrorListener((player, what, extra) -> {
            if (movieView != view || movieSession != session || !session.acceptsErrorFrom(player)) return true;
            Log.e(TAG, "Movie playback failed: " + what + "/" + extra);
            if (!activityResumed) {
                // A released background surface is not a completed movie.
                // Retry the same in-process session when foreground is ready.
                session.surfaceLost();
                movieNeedsReprepare = true;
            } else {
                finishMovieSession(session, view, notifyNative);
            }
            return true;
        });
        view.setOnTouchListener((ignored, event) -> {
            if (event.getAction() == MotionEvent.ACTION_UP && session.canAcceptSkip()) {
                finishMovieSession(session, view, notifyNative);
            }
            return true;
        });
        view.getHolder().addCallback(new SurfaceHolder.Callback() {
            @Override public void surfaceCreated(SurfaceHolder holder) { }
            @Override public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) { }
            @Override public void surfaceDestroyed(SurfaceHolder holder) {
                if (movieView == view && movieSession == session) session.surfaceLost();
            }
        });

        // VideoView measures itself to the video's aspect ratio. Its measured
        // size can be smaller than MATCH_PARENT, so center it in the content frame.
        addContentView(view, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT, Gravity.CENTER));
        view.setVideoURI(Uri.fromFile(movieFile));
    }

    private void finishMovie(boolean notifyNative) {
        if (movieSession != null && movieView != null) {
            finishMovieSession(movieSession, movieView, notifyNative);
        }
    }

    private void applyMoviePlayback(MoviePlaybackSession session, VideoView view) {
        if (movieView != view || movieSession != session) return;
        int action = session.takePlaybackAction();
        if (action == MoviePlaybackSession.NO_ACTION) return;
        if (action >= 0) view.seekTo(action);
        view.start();
        Log.i(TAG, "Movie lifecycle: playback resumed, seek=" + action);
    }

    private void finishMovieSession(MoviePlaybackSession session, VideoView view, boolean notifyNative) {
        if (movieView != view || !session.finishIfCurrent(movieSession)) return;
        Log.i(TAG, "Movie diagnostic: finish notifyNative=" + notifyNative + " hasView=" + (movieView != null));
        movieView = null;
        movieSession = null;
        activeMovieFile = null;
        movieNeedsReprepare = false;
        if (view != null) {
            view.stopPlayback();
            if (view.getParent() instanceof ViewGroup) {
                ((ViewGroup) view.getParent()).removeView(view);
            }
        }
        if (notifyNative) {
            nativeMovieFinished();
        }
    }
}
