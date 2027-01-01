#[path = "../src/spymouse_goals_layout.rs"]
mod geometry;
use geometry::*;

#[test]
fn panel_encloses_icons_and_is_centered() {
    let g = layout(1024.0,768.0,1.0).unwrap();
    let p = g.panel();
    assert_eq!(p, Rect{x:400.0,y:10.0,width:224.0,height:54.0});
    for glyph in g.glyphs {
        assert!(p.contains(glyph.icon.x,glyph.icon.y));
        assert!(p.contains(glyph.icon.x+40.0,glyph.icon.y+40.0));
    }
}

#[test]
fn tap_consumes_sequence_and_pauses_only_on_release() {
    let p=Some(layout(1024.0,768.0,1.0).unwrap().panel());
    let mut t=PanelTouch::default();
    assert_eq!(t.handle(p,3,1,512.0,30.0),TouchAction::Consume);
    assert_eq!(t.handle(p,4,1,514.0,31.0),TouchAction::Consume);
    assert_eq!(t.handle(p,5,1,514.0,31.0),TouchAction::Pause);
    assert_eq!(t.handle(p,5,1,514.0,31.0),TouchAction::Forward);
}

#[test]
fn crossing_panel_from_outside_is_gameplay() {
    let p=Some(layout(1024.0,768.0,1.0).unwrap().panel());
    let mut t=PanelTouch::default();
    for (kind,y) in [(3,120.0),(4,30.0),(5,30.0)] {
        assert_eq!(t.handle(p,kind,1,512.0,y),TouchAction::Forward);
    }
}

#[test]
fn drag_out_then_back_cancels_click_but_consumes_release() {
    let p=Some(layout(1024.0,768.0,1.0).unwrap().panel());
    let mut t=PanelTouch::default();
    assert_eq!(t.handle(p,3,1,512.0,30.0),TouchAction::Consume);
    assert_eq!(t.handle(p,4,1,512.0,100.0),TouchAction::Consume);
    assert_eq!(t.handle(p,5,1,512.0,30.0),TouchAction::Consume);
}

#[test]
fn hidden_panel_cancels_without_orphaning_owned_touch() {
    let p=Some(layout(1024.0,768.0,1.0).unwrap().panel());
    let mut t=PanelTouch::default();
    assert_eq!(t.handle(p,3,1,512.0,30.0),TouchAction::Consume);
    assert_eq!(t.handle(None,4,1,512.0,30.0),TouchAction::Consume);
    assert_eq!(t.handle(p,5,1,512.0,30.0),TouchAction::Consume);
    assert_eq!(t.handle(None,3,1,512.0,30.0),TouchAction::Forward);
}

#[test]
fn second_pointer_does_not_release_first_and_new_down_recovers() {
    let p=Some(layout(1024.0,768.0,1.0).unwrap().panel());
    let mut t=PanelTouch::default();
    assert_eq!(t.handle(p,3,1,512.0,30.0),TouchAction::Consume);
    assert_eq!(t.handle(p,5,2,512.0,30.0),TouchAction::Forward);
    assert_eq!(t.handle(p,3,1,512.0,130.0),TouchAction::Forward);
    assert_eq!(t.handle(p,5,1,512.0,30.0),TouchAction::Forward);
}
