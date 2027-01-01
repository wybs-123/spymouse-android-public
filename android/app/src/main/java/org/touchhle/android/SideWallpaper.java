package org.touchhle.android;

import android.content.Context;
import android.graphics.*;
import android.view.View;

/** Passive decoration outside the original iPad viewport; never a game transform. */
final class SideWallpaper extends View {
    private final View surface;
    private final Paint paper = new Paint(Paint.FILTER_BITMAP_FLAG);
    private final Paint shade = new Paint();
    private final int[] surfaceLocation = new int[2], overlayLocation = new int[2];
    private final Matrix matrix = new Matrix();
    private BitmapShader shader;

    SideWallpaper(Context context, View surface) {
        super(context);
        this.surface = surface;
        setClickable(false);
        setFocusable(false);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        try (java.io.InputStream stream = context.getAssets().open("side-wallpaper/bg_pattern.png")) {
            Bitmap bitmap = BitmapFactory.decodeStream(stream);
            if (bitmap != null) {
                shader = new BitmapShader(bitmap, Shader.TileMode.REPEAT, Shader.TileMode.REPEAT);
                paper.setShader(shader);
            }
        } catch (java.io.IOException error) {
            android.util.Log.w("touchHLE", "Side wallpaper unavailable; keeping black bars", error);
        }
        shade.setColor(0x88000000);
        surface.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob) -> invalidate());
    }

    @Override protected void onDraw(Canvas canvas) {
        if (shader == null || surface.getWidth() <= 0 || surface.getHeight() <= 0) return;
        surface.getLocationOnScreen(surfaceLocation);
        getLocationOnScreen(overlayLocation);
        int x = surfaceLocation[0] - overlayLocation[0];
        int y = surfaceLocation[1] - overlayLocation[1];
        int w = surface.getWidth(), h = surface.getHeight();
        // Same rounding as native aspect_fit_viewport, with a one-pixel safety margin.
        int contentWidth = Math.min(w, (int)(((long)h * 4 + 1) / 3));
        int left = x + (w - contentWidth) / 2;
        int right = left + contentWidth;
        matrix.setScale(h / 768f, h / 768f);
        shader.setLocalMatrix(matrix);
        drawStrip(canvas, x, y, left - 1, y + h);
        drawStrip(canvas, right + 1, y, x + w, y + h);
    }

    private void drawStrip(Canvas canvas, int l, int t, int r, int b) {
        if (r <= l) return;
        canvas.drawRect(l, t, r, b, paper);
        canvas.drawRect(l, t, r, b, shade);
    }
}
