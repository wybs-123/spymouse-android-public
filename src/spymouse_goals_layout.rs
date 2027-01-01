// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Bottom panel geometry and touch ownership for three original goal icons.
//!
//! Coordinates are logical game pixels with a bottom-left origin. This module
//! Owns no textures, timers, saved data, or goal eligibility rules.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub start: [f32; 2],
    pub end: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FailureMark {
    pub lines: [Line; 2],
    pub stroke_width: f32,
    pub color: [f32; 4],
}

/// Labels supplied by the rule evaluator; neither variant evaluates a goal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayState {
    Pending,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphLayout {
    pub icon: Rect,
    pub icon_color: [f32; 4],
    pub failure_mark: FailureMark,
}

impl GlyphLayout {
    /// The original icon remains visible in both states. Only Failed adds X.
    pub fn failure_for(&self, state: DisplayState) -> Option<FailureMark> {
        match state {
            DisplayState::Pending => None,
            DisplayState::Failed => Some(self.failure_mark),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoalsLayout {
    pub glyphs: [GlyphLayout; 3],
}

impl GoalsLayout {
    pub fn panel(&self) -> Rect {
        let middle = self.glyphs[1].icon;
        let size = middle.width;
        Rect {
            x: middle.x + size * 0.5 - size * 2.8,
            y: size * 0.25,
            width: size * 5.6,
            height: size * 1.35,
        }
    }
}

impl Rect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TouchAction {
    Forward,
    Consume,
    Pause,
}

#[derive(Default)]
pub struct PanelTouch {
    captured: Option<(i32, f32, f32, bool)>,
}

impl PanelTouch {
    pub fn handle(
        &mut self,
        panel: Option<Rect>,
        kind: i32,
        id: i32,
        x: f32,
        y: f32,
    ) -> TouchAction {
        let inside = panel.is_some_and(|p| p.contains(x, y));
        // A new DOWN for the same slot also recovers a cancelled/missing UP.
        if kind == 3 && self.captured.is_some_and(|c| c.0 == id) {
            self.captured = None;
        }
        if kind == 3 && self.captured.is_none() && inside && (1..=2).contains(&id) {
            self.captured = Some((id, x, y, true));
            return TouchAction::Consume;
        }
        if let Some((owner, start_x, start_y, eligible)) = self.captured.as_mut() {
            if *owner == id && (kind == 4 || kind == 5) {
                *eligible &= inside && (x - *start_x).hypot(y - *start_y) <= 12.0;
                let pause = *eligible && kind == 5;
                if kind == 5 {
                    self.captured = None;
                }
                return if pause {
                    TouchAction::Pause
                } else {
                    TouchAction::Consume
                };
            }
        }
        TouchAction::Forward
    }
}

/// Lay out a compact bottom panel; level-specific overlap needs device review.
/// Nonfinite inputs, nonpositive/implausibly large dimensions, or a strip whose
/// icons would be smaller than 8 logical pixels return None. Finite alpha is
/// clamped to 0..1, including fully transparent HUD transitions.
pub fn layout(width: f32, height: f32, hud_alpha: f32) -> Option<GoalsLayout> {
    if !width.is_finite()
        || !height.is_finite()
        || !hud_alpha.is_finite()
        || width <= 0.0
        || height <= 0.0
        || width > 16384.0
        || height > 16384.0
    {
        return None;
    }

    // 224 x 54 original-style backing, 10 px above the bottom at baseline.
    let size = 40.0_f32.min(width * 0.50 / 5.60).min(height / 1.60);
    if size < 8.0 {
        return None;
    }
    let gap = size * 0.15;
    let strip_width = size * 3.0 + gap * 2.0;
    let first_x = width * 0.5 - strip_width * 0.5;
    let y = size * 0.425;
    let alpha = hud_alpha.clamp(0.0, 1.0);

    let glyphs = [0.0, 1.0, 2.0].map(|index| {
        let icon = Rect {
            x: first_x + index * (size + gap),
            y,
            width: size,
            height: size,
        };
        let mark_size = size * 0.30;
        let inset = size * 0.05;
        let stroke_width = size * 0.0625;
        let half_stroke = stroke_width * 0.5;
        let right = icon.x + size - inset - half_stroke;
        let top = icon.y + size - inset - half_stroke;
        let left = icon.x + size - inset - mark_size + half_stroke;
        let bottom = icon.y + size - inset - mark_size + half_stroke;
        GlyphLayout {
            icon,
            icon_color: [1.0, 1.0, 1.0, alpha],
            failure_mark: FailureMark {
                lines: [
                    Line {
                        start: [left, bottom],
                        end: [right, top],
                    },
                    Line {
                        start: [left, top],
                        end: [right, bottom],
                    },
                ],
                stroke_width,
                color: [0.95, 0.12, 0.12, alpha],
            },
        }
    });
    Some(GoalsLayout { glyphs })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
    }

    #[test]
    fn ipad_baseline_has_three_forty_pixel_icons_in_bottom_band() {
        let result = layout(1024.0, 768.0, 1.0).unwrap();
        for glyph in result.glyphs {
            close(glyph.icon.width, 40.0);
            close(glyph.icon.height, 40.0);
            close(glyph.icon.y, 17.0);
            assert_eq!(glyph.icon_color, [1.0; 4]);
        }
        close(result.glyphs[1].icon.x - result.glyphs[0].icon.x, 46.0);
        close(result.glyphs[2].icon.x - result.glyphs[1].icon.x, 46.0);
    }

    #[test]
    fn strip_is_centered_at_screen_bottom() {
        for width in [320.0, 480.0, 768.0, 1024.0, 2560.0] {
            let result = layout(width, 768.0, 1.0).unwrap();
            let first = result.glyphs[0].icon;
            let last = result.glyphs[2].icon;
            close((first.x + last.x + last.width) / 2.0, width * 0.5);
            assert!(first.y < 30.0);
        }
    }

    #[test]
    fn narrow_portrait_surface_scales_the_whole_strip_uniformly() {
        let result = layout(320.0, 480.0, 1.0).unwrap();
        let size = result.glyphs[0].icon.width;
        assert!(size < 36.0 && size > 8.0);
        close(size, 320.0 * 0.50 / 5.60);
        for glyph in result.glyphs {
            close(glyph.icon.width, size);
            close(glyph.icon.height, size);
            close(glyph.icon.y, size * 0.425);
        }
        close(
            result.glyphs[1].icon.x - result.glyphs[0].icon.x,
            size * 1.15,
        );
    }

    #[test]
    fn pending_has_no_failure_mark_and_failed_has_one_without_changing_icon() {
        let glyph = layout(1024.0, 768.0, 1.0).unwrap().glyphs[0];
        let before = glyph;
        assert_eq!(glyph.failure_for(DisplayState::Pending), None);
        assert_eq!(
            glyph.failure_for(DisplayState::Failed),
            Some(glyph.failure_mark)
        );
        assert_eq!(glyph, before);
    }

    #[test]
    fn failure_x_has_two_crossing_strokes_in_icon_upper_right() {
        let glyph = layout(1024.0, 768.0, 1.0).unwrap().glyphs[0];
        let mark = glyph.failure_mark;
        let [a, b] = mark.lines;
        assert!(a.start[0] < a.end[0] && a.start[1] < a.end[1]);
        assert!(b.start[0] < b.end[0] && b.start[1] > b.end[1]);
        close(a.start[0], b.start[0]);
        close(a.end[0], b.end[0]);
        close(a.start[1], b.end[1]);
        close(a.end[1], b.start[1]);
        close(mark.stroke_width, 2.5);
        assert_eq!(mark.color, [0.95, 0.12, 0.12, 1.0]);
        for line in mark.lines {
            for point in [line.start, line.end] {
                assert!(point[0] > glyph.icon.x + glyph.icon.width * 0.5);
                assert!(point[1] > glyph.icon.y + glyph.icon.height * 0.5);
                assert!(point[0] + mark.stroke_width / 2.0 <= glyph.icon.x + glyph.icon.width);
                assert!(point[1] + mark.stroke_width / 2.0 <= glyph.icon.y + glyph.icon.height);
            }
        }
    }

    #[test]
    fn marks_and_icons_follow_hud_alpha_including_zero() {
        for (input, expected) in [
            (-0.1, 0.0),
            (0.0, 0.0),
            (0.25, 0.25),
            (1.0, 1.0),
            (2.0, 1.0),
        ] {
            for glyph in layout(1024.0, 768.0, input).unwrap().glyphs {
                close(glyph.icon_color[3], expected);
                close(glyph.failure_mark.color[3], expected);
            }
        }
    }

    #[test]
    fn unknown_nonfinite_or_invalid_dimensions_have_no_layout() {
        for bad in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -1.0,
            0.0,
            20000.0,
        ] {
            assert!(layout(bad, 768.0, 1.0).is_none());
            assert!(layout(1024.0, bad, 1.0).is_none());
        }
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(layout(1024.0, 768.0, bad).is_none());
        }
    }

    #[test]
    fn impossibly_small_surface_returns_none_instead_of_overlapping() {
        assert!(layout(20.0, 480.0, 1.0).is_none());
        assert!(layout(320.0, 5.0, 1.0).is_none());
    }

    #[test]
    fn short_surface_scales_down_without_clipping_top_or_bottom() {
        for glyph in layout(1024.0, 24.0, 1.0).unwrap().glyphs {
            assert!(glyph.icon.width < 40.0);
            assert!(glyph.icon.y >= 0.0);
            assert!(glyph.icon.y + glyph.icon.height <= 24.0);
        }
    }

    #[test]
    fn supported_dimensions_never_overlap_each_other_or_leave_viewport() {
        for width in (100..=2560).step_by(31) {
            for height in [24.0, 320.0, 480.0, 768.0, 1600.0] {
                let result = layout(width as f32, height, 0.8).unwrap();
                for (i, glyph) in result.glyphs.iter().enumerate() {
                    let rect = glyph.icon;
                    assert!(rect.x >= 0.0 && rect.y >= 0.0);
                    assert!(rect.x + rect.width <= width as f32);
                    assert!(rect.y + rect.height <= height);
                    assert!(rect.width >= 8.0 && rect.width <= 40.0);
                    close(rect.width, rect.height);
                    if i > 0 {
                        let previous = result.glyphs[i - 1].icon;
                        assert!(previous.x + previous.width < rect.x);
                    }
                }
            }
        }
    }
}
