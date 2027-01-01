package org.touchhle.android;

import android.content.Context;
import android.animation.ValueAnimator;
import android.graphics.*;
import android.text.*;
import android.view.*;
import android.view.animation.OvershootInterpolator;

/** Modal preview using the original iPad pause backing and achievement badges. */
final class GoalPreview extends View {
    interface Answer { void accept(String token, boolean start); }
    private final Answer answer;
    private final Bitmap backing, button, buttonOver, back, backOver, mapNodes;
    private final Bitmap[][] icons = new Bitmap[30][2];
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    private final TextPaint text = new TextPaint(Paint.ANTI_ALIAS_FLAG);
    private final RectF startRect = new RectF(148, 445, 364, 512);
    private final RectF backRect = new RectF(27, 37, 96, 109);
    private String token;
    private String[] fields;
    private float scale = 1, left, top;
    private int pressed;
    private boolean boss;
    private float entrance = 1;
    private ValueAnimator entranceAnimator;
    GoalPreview(Context context, Answer answer) {
        super(context); this.answer = answer;
        backing = load("goal-preview/popup_pause_2.png");
        button = load("goal-preview/btn_play.png");
        buttonOver = load("goal-preview/btn_play_over.png");
        back = load("goal-preview/btn_back.png");
        backOver = load("goal-preview/btn_back_over.png");
        mapNodes = load("goal-preview/map_nodes.png");
        for (int k=0;k<30;k++) for (int s=0;s<2;s++) icons[k][s]=load("goal-ui/"+k+"_"+s+".png");
        text.setTypeface(Typeface.createFromAsset(context.getAssets(), "goal-ui/SPYmouse_efigs.ttf"));
        setClickable(true); setFocusable(true); setVisibility(GONE);
        setContentDescription("关卡成就预览，左上返回，底部进入游戏");
    }
    private Bitmap load(String path) {
        try (java.io.InputStream stream=getContext().getAssets().open(path)) { return BitmapFactory.decodeStream(stream); }
        catch (java.io.IOException e) { android.util.Log.e("GoalPreview", "Missing original preview asset: "+path,e); return null; }
    }
    void show(String payload) {
        String[] next = payload.split("\t", -1);
        if (next.length != 7 && next.length != 8 && next.length != 9) return;
        stopEntrance();
        token=next[0]; fields=next; pressed=0; boss=next.length>=8 && "B".equals(next[7]);
        android.util.Log.i("GoalPreview","Preview fields="+next.length+", boss="+boss+", token="+token);
        setContentDescription(boss?"Boss 关卡预览，左上返回，底部进入游戏":"关卡成就预览，左上返回，底部进入游戏");
        entrance=0;
        setVisibility(VISIBLE); bringToFront(); requestFocus(); invalidate();
        entranceAnimator=ValueAnimator.ofFloat(0,1);
        entranceAnimator.setDuration(420);
        entranceAnimator.setInterpolator(new OvershootInterpolator(1.8f));
        entranceAnimator.addUpdateListener(a->{entrance=(float)a.getAnimatedValue();invalidate();});
        entranceAnimator.start();
    }
    private void stopEntrance() {
        if(entranceAnimator!=null){entranceAnimator.cancel();entranceAnimator=null;}
    }
    void cancel() { finish(false); }
    private void finish(boolean start) {
        if (token == null) return;
        String active=token; token=null; pressed=0; stopEntrance();
        setVisibility(GONE); answer.accept(active,start);
    }
    private void label(Canvas c,String value,float x,float y,int color,float size) {
        text.setColor(color);text.setTextSize(size);c.drawText(value,x,y,text);
    }
    @Override protected void onDraw(Canvas c) {
        if(fields==null)return;
        c.drawColor(Color.argb(Math.round(136*Math.max(0,Math.min(1,entrance))),0,0,0));
        scale=0.8f*Math.min(getWidth()/600f,getHeight()/650f)*Math.max(0.01f,entrance);
        left=(getWidth()-512*scale)/2; top=(getHeight()-548*scale)/2;
        // Centered pop/overshoot/settle; touch uses the identical transform.
        c.save();c.translate(left,top);c.scale(scale,scale);
        if(backing!=null)c.drawBitmap(backing,null,new RectF(0,0,512,548),paint);
        Bitmap backImage=pressed==2 && backOver!=null?backOver:back;
        if(backImage!=null)c.drawBitmap(backImage,null,backRect,paint);
        text.setTextSize(32);text.setColor(0xfffff7df);
        String title=fields.length>=9 && !fields[8].isEmpty()?fields[8]:"关卡";
        // Keep long localized names clear of the separate back button.
        if(text.measureText(title)>300) text.setTextSize(32*300/text.measureText(title));
        c.drawText(title,256-text.measureText(title)/2,94,text);
        if(boss && mapNodes!=null) {
            // Original map_nodes atlas: eight 74 x 46 cells; cell 4 is the boss button.
            c.drawBitmap(mapNodes,new Rect(296,0,370,46),new RectF(145,213,367,351),paint);
        }
        for(int i=0;!boss && i<3;i++) {
            String[] mark=fields[1+i*2].split(":",-1);
            int kind=-1;try{kind=Integer.parseInt(mark[1]);}catch(Exception ignored){}
            boolean done=mark.length==2&&"A".equals(mark[0]);
            float y=163+i*88;
            if(kind<0||kind>=30){label(c,"本关无此项成就",115,y+30,0xff806343,18);continue;}
            Bitmap icon=icons[kind][done?1:0];
            if(icon!=null)c.drawBitmap(icon,null,new RectF(39,y-7,107,y+61),paint);
            label(c,done?"已完成":"未完成",119,y+9,done?0xffa46a13:0xff806343,15);
            text.setTextSize(21);text.setColor(0xff604429);
            String requirement=fields[2+i*2].isEmpty()?"要求暂不可用":fields[2+i*2];
            StaticLayout lines=StaticLayout.Builder.obtain(requirement,0,requirement.length(),text,340)
                .setMaxLines(3).setEllipsize(TextUtils.TruncateAt.END).setIncludePad(false).build();
            c.save();c.translate(119,y+20);lines.draw(c);c.restore();
        }
        Bitmap playImage=pressed==1 && buttonOver!=null?buttonOver:button;
        if(playImage!=null)c.drawBitmap(playImage,null,startRect,paint);
        text.setTextSize(25);text.setColor(0xfffff7df);
        c.drawText("进入游戏",256-text.measureText("进入游戏")/2,488,text);
        c.restore();
    }
    @Override public boolean onTouchEvent(MotionEvent e) {
        if(token==null || (entranceAnimator!=null && entranceAnimator.isRunning()))return true;
        float x=(e.getX()-left)/scale,y=(e.getY()-top)/scale;
        int hit=startRect.contains(x,y)?1:backRect.contains(x,y)?2:0;
        if(e.getActionMasked()==MotionEvent.ACTION_DOWN) pressed=hit;
        else if(e.getActionMasked()==MotionEvent.ACTION_UP){if(pressed!=0&&hit==pressed)finish(hit==1);pressed=0;performClick();}
        else if(e.getActionMasked()==MotionEvent.ACTION_CANCEL)pressed=0;
        invalidate();
        return true;
    }
    @Override public boolean performClick(){super.performClick();return true;}
    @Override public boolean onKeyUp(int key,KeyEvent event){if(key==KeyEvent.KEYCODE_BACK){cancel();return true;}return super.onKeyUp(key,event);}
}
