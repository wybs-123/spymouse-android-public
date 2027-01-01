package org.touchhle.android;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Typeface;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.RectF;
import android.os.SystemClock;
import android.text.Layout;
import android.text.StaticLayout;
import android.text.TextPaint;
import android.view.MotionEvent;
import android.view.View;

/** App-local, display-only goals. Never takes ownership of a touch gesture. */
final class GoalSidebar extends View {
    private final TextPaint text = new TextPaint(Paint.ANTI_ALIAS_FLAG);
    private String[] fields = new String[0];
    private String payload = "";
    private long receivedAt;
    private final Bitmap[][] icons = new Bitmap[30][2];
    private final Paint imagePaint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);

    GoalSidebar(Context context) {
        super(context);
        setClickable(false);
        setFocusable(false);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        setVisibility(GONE);
        text.setTypeface(Typeface.createFromAsset(context.getAssets(), "goal-ui/SPYmouse_efigs.ttf"));
        // Original Latin/digits; Android fallback supplies the Chinese glyphs.
        text.setShadowLayer(2, 0, 1.5f, 0xff6c482c);
        for (int kind = 0; kind < 30; kind++) {
            for (int state = 0; state < 2; state++) {
                try (java.io.InputStream stream = context.getAssets().open("goal-ui/" + kind + "_" + state + ".png")) {
                    icons[kind][state] = BitmapFactory.decodeStream(stream);
                } catch (java.io.IOException error) {
                    android.util.Log.w("GoalSidebar", "Original goal icon unavailable", error);
                }
            }
        }
    }

    void update(String value) {
        receivedAt = SystemClock.elapsedRealtime();
        if (value == null || value.isEmpty()) {
            payload = "";
            fields = new String[0];
            setVisibility(GONE);
            return;
        }
        // A heartbeat still renews receivedAt above, but need not reorder/redraw.
        if (value.equals(payload) && getVisibility() == VISIBLE) return;
        String[] next = value.split("\t", -1);
        if (next.length != 6) { setVisibility(GONE); return; }
        if (!value.equals(payload)) {
            payload = value;
            fields = next;
            invalidate();
        }
        if (getVisibility() != VISIBLE) {
            setVisibility(VISIBLE);
            bringToFront();
        }
    }

    void hideStale(boolean blocked) {
        if (blocked || SystemClock.elapsedRealtime() - receivedAt > 1500) {
            setVisibility(GONE);
        }
    }

    @Override public boolean dispatchTouchEvent(MotionEvent event) {
        return false;
    }

    @Override protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        if (fields.length != 6) return;
        float scale = Math.min(getWidth() / 1024f, getHeight() / 768f);
        float size = 15 * scale;
        float padding = 8 * scale;
        int width = Math.max(1, (int) (340 * scale));
        // Anchor to the original centered 4:3 game, below its top HUD.
        float gameLeft = (getWidth() - 1024 * scale) / 2;
        float gameTop = (getHeight() - 768 * scale) / 2;
        float x = gameLeft + 20 * scale;
        float y = gameTop + 66 * scale;
        text.setTextSize(size);
        for (int i = 0; i < 3; i++) {
            String[] marker = fields[i * 2].split(":", -1);
            if (marker.length != 2 || "-".equals(marker[0])) continue;
            String state = marker[0];
            int kind;
            try { kind = Integer.parseInt(marker[1]); } catch (NumberFormatException error) { continue; }
            if (kind < 0 || kind >= 30) continue;
            if ("H".equals(state)) {
                text.setColor(0xffff6938);
            } else if ("F".equals(state)) {
                text.setColor(0xffffaa79);
            } else if ("A".equals(state)) {
                text.setColor(0xffffd75d);
            } else {
                text.setColor(0xfffff7df);
            }
            float iconSize = 28 * scale;
            float labelWidth = iconSize + 8 * scale;
            Bitmap icon = icons[kind][("A".equals(state) || "H".equals(state)) ? 1 : 0];
            if (icon != null) {
                float ratio = Math.min(iconSize / icon.getWidth(), iconSize / icon.getHeight());
                float iw = icon.getWidth() * ratio, ih = icon.getHeight() * ratio;
                float ix = x + (iconSize - iw) / 2;
                canvas.drawBitmap(icon, null, new RectF(ix, y, ix + iw, y + ih), imagePaint);
            }
            if ("F".equals(state)) {
                canvas.drawText("×", x + iconSize - 7 * scale, y + iconSize, text);
            }
            int bodyWidth = Math.max(1, width - (int) Math.ceil(labelWidth));
            String description = ("H".equals(state) ? "已完成 · " : "") + fields[i * 2 + 1];
            StaticLayout body = new StaticLayout(description, text,
                    bodyWidth, Layout.Alignment.ALIGN_NORMAL, 1.15f, 0, false);
            canvas.save();
            canvas.translate(x + labelWidth, y);
            body.draw(canvas);
            canvas.restore();
            y += Math.max(body.getHeight(), iconSize) + 5 * scale;
        }
    }
}
