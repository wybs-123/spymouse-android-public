extern crate rusttype;

use rusttype::{Font, Scale, point};

fn main() {
    let path = std::env::args().nth(1).expect("font path");
    let text = std::env::args().nth(2).expect("text");
    let bytes = std::fs::read(path).unwrap();
    let font = Font::try_from_vec(bytes).unwrap();
    for c in text.chars() {
        let glyph = font.glyph(c).scaled(Scale::uniform(40.0)).positioned(point(0.0, 40.0));
        let id = glyph.id().0;
        let bounds = glyph.pixel_bounding_box();
        let mut coverage = 0.0f32;
        glyph.draw(|_, _, value| coverage += value);
        println!("U+{:04X} id={} bounds={:?} coverage={}", c as u32, id, bounds, coverage);
    }
}
