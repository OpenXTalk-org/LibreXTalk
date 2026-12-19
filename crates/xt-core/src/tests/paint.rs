//! Painting in images (PNT-1 to PNT-12) and an image's pixels (IMG-3).

use super::*;
use crate::paint::{ImageCodec, Pixels};

/// A stand-in for `xt-image`'s codec, which these tests can't use (it
/// depends on this crate): "XTPX", the width and height, then the pixels.
struct RawCodec;

impl ImageCodec for RawCodec {
    fn decode(&self, bytes: &[u8]) -> Result<Pixels, String> {
        let rest = bytes.strip_prefix(b"XTPX").ok_or("not raw pixels")?;
        let num = |i: usize| u32::from_be_bytes(rest[i..i + 4].try_into().unwrap()) as usize;
        let (width, height) = (num(0), num(4));
        Ok(Pixels {
            width,
            height,
            rgba: rest[8..].to_vec(),
        })
    }

    fn encode_png(&self, p: &Pixels) -> Vec<u8> {
        let mut out = b"XTPX".to_vec();
        out.extend((p.width as u32).to_be_bytes());
        out.extend((p.height as u32).to_be_bytes());
        out.extend(&p.rgba);
        out
    }
}

fn painter() -> (Interpreter, Capture) {
    let mut interp = Interpreter::new();
    interp.set_image_codec(Box::new(RawCodec));
    (interp, Capture::default())
}

fn paint(src: &str) -> Capture {
    let (mut interp, mut host) = painter();
    interp
        .run_source(src, &mut host)
        .expect("script should run");
    host
}

/// Which pixels of a row are painted: `#` where the alpha isn't 0.
const ROW: &str = r##"
function paintedRow pImage, pRow
  put the alphaData of image pImage into tAlpha
  put the width of image pImage into tWidth
  put empty into tOut
  repeat with x = 1 to tWidth
    if byteToNum(byte (pRow * tWidth + x) of tAlpha) > 0 then put "#" after tOut else put "." after tOut
  end repeat
  return tOut
end paintedRow
"##;

#[test]
fn a_paint_tool_paints_a_new_image_as_large_as_the_card() {
    // PNT-8: with no image under the press, OpenXTalk makes one the size of
    // the card (observed in OXT-Beyond, 2026-12-11); a second stroke paints
    // in it. The pencil paints the penColor.
    let host = paint(&format!(
        "{ROW}
set the width of this stack to 20
set the height of this stack to 10
choose pencil tool
drag from 2,3 to 5,3
put the number of images && the rect of image 1
drag from 2,5 to 2,5
put the number of images
put paintedRow(1, 3)
put paintedRow(1, 5)
put byteToNum(byte 4 * (3 * 20 + 2) + 2 of the imageData of image 1)
put the length of the imageData of image 1 && the length of the maskData of image 1"
    ));
    assert_eq!(
        host.out,
        [
            "1 0,0,20,10",
            "1",
            "..####..............",
            "..#.................",
            "0",
            "800 200",
        ]
    );
}

#[test]
fn draw_multiple_and_draw_centered_are_the_images_own() {
    // PNT-5, PNT-7: brushMultiples leaves a rectangle every multiSpace
    // pixels; drawCentered draws one out from its center. HyperCard's
    // global `the multiple` works too.
    let host = paint(&format!(
        "{ROW}
create image \"I\"
set the rect of image \"I\" to 0,0,12,8
set the filled to false
choose rectangle tool
set the brushMultiples of image \"I\" to true
set the multiSpace to 3
drag from 0,0 to 9,0
put paintedRow(\"I\", 0)
put the brushMultiples of image \"I\" && the multiple
create image \"J\"
set the rect of image \"J\" to 20,0,32,8
set the drawCentered of image \"J\" to true
drag from 25,3 to 27,5
put paintedRow(\"J\", 1)
put paintedRow(\"J\", 3)"
    ));
    assert_eq!(
        host.out,
        ["##########..", "true false", "...#####....", "...#...#....",]
    );
}

#[test]
fn brush_mirrors_paint_each_stroke_again() {
    // PNT-6: 2 mirrors, down and across the middle of an 8 by 6 image.
    let host = paint(&format!(
        "{ROW}
create image \"I\"
set the rect of image \"I\" to 0,0,8,6
set the brushMirrors of image \"I\" to 2
choose pencil tool
drag from 1,1 to 2,1
put paintedRow(\"I\", 1)
put paintedRow(\"I\", 4)
put paintedRow(\"I\", 2)
try
  set the brushMirrors of image \"I\" to 9
catch tError
  put tError
end try"
    ));
    assert_eq!(
        host.out,
        [
            ".##..##.",
            ".##..##.",
            "........",
            "The brushMirrors is a whole number from 0 to 8, not \"9\"",
        ]
    );
}

#[test]
fn image_data_alpha_data_and_mask_data() {
    // IMG-3, as OpenXTalk gives them (observed in OXT-Beyond, 2026-12-11):
    // a new image is transparent; the imageData is a zero byte and then
    // red, green, and blue; setting it keeps the alpha.
    let host = paint(
        "create image \"I\"
set the rect of image \"I\" to 0,0,2,1
put the length of the imageData of image \"I\" && byteToNum(byte 1 of the alphaData of image \"I\")
put numToByte(0) & numToByte(255) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(255) into tData
set the imageData of image \"I\" to tData
put byteToNum(byte 2 of the imageData of image \"I\") && byteToNum(byte 1 of the alphaData of image \"I\")
set the alphaData of image \"I\" to numToByte(255) & numToByte(128)
put byteToNum(byte 2 of the alphaData of image \"I\") && byteToNum(byte 2 of the maskData of image \"I\")
set the maskData of image \"I\" to numToByte(0) & numToByte(1)
put byteToNum(byte 1 of the alphaData of image \"I\") && byteToNum(byte 2 of the alphaData of image \"I\")",
    );
    assert_eq!(host.out, ["8 0", "255 0", "128 255", "0 255"]);
    // WRN-2: they are built, so setting them warns of nothing.
    assert_eq!(host.warnings, Vec::<String>::new());
}

#[test]
fn clear_pixels_let_the_mouse_through() {
    // IMG-4, as OpenXTalk's controlAtLoc (observed 2026-12-18): an image's
    // fully transparent pixels belong to what is under them, for
    // controlAtLoc, a browse `click at`, and the pointer tool; a paint tool
    // still paints there.
    let host = paint(
        "create button \"Under\"
set the rect of button \"Under\" to 0,0,4,2
set the script of button \"Under\" to \"on mouseUp; put button; end mouseUp\"
create image \"Over\"
set the rect of image \"Over\" to 0,0,4,2
set the script of image \"Over\" to \"on mouseUp; put image; end mouseUp\"
put numToByte(0) & numToByte(0) & numToByte(255) & numToByte(255) into tRow
set the alphaData of image \"Over\" to tRow & tRow
put controlAtLoc(\"0,1\") && controlAtLoc(\"3,1\")
click at 0,1
click at 3,1
choose pointer tool
drag from 0,1 to 0,2
put the top of button \"Under\" && the top of image \"Over\"
choose pencil tool
drag from 0,0 to 0,0
put (byteToNum(byte 1 of the alphaData of image \"Over\") > 0) && the number of images",
    );
    assert_eq!(
        host.out,
        ["control 1 control 2", "button", "image", "1 0", "true 1"]
    );
}

#[test]
fn undo_takes_back_a_stroke() {
    // PNT-8, EDM-10: a stroke in an image gets its picture back; a stroke
    // that made the image takes the image away.
    let host = paint(&format!(
        "{ROW}
create image \"I\"
set the rect of image \"I\" to 0,0,6,2
choose pencil tool
drag from 0,0 to 5,0
put paintedRow(\"I\", 0)
undo
put paintedRow(\"I\", 0)
redo
put paintedRow(\"I\", 0)
drag from 10,10 to 12,10
put the number of images
undo
put the number of images"
    ));
    assert_eq!(host.out, ["######", "......", "######", "2", "1"]);
}

#[test]
fn hypercards_tool_names_are_openxtalks() {
    // PNT-8: as `the tool` reports them in OXT-Beyond (2026-12-11).
    let host = paint(
        "choose round rect tool
put the tool
choose reg polygon tool
put the tool
choose spray can tool
put the tool",
    );
    assert_eq!(
        host.out,
        [
            "rounded rectangle tool",
            "regular polygon tool",
            "spray tool"
        ]
    );
}

#[test]
fn without_a_codec_painting_warns_and_makes_nothing() {
    // IMG-1: a program may leave the codec out.
    let host = run_full(
        "choose brush tool
drag from 1,1 to 5,5
put the number of images",
    );
    assert_eq!(host.out, ["0"]);
    assert!(host.warnings.iter().any(|w| w.contains("picture codec")));
}

#[test]
fn painting_empties_the_svg_the_pixels_came_from() {
    // PNT-3: once painted, the pixels no longer match the SVG, so the
    // svgXML goes and the painted pixels stay. On the page the SVG was
    // drawn as pixels first (DRW-4); here they are put there by hand.
    let (mut interp, mut host) = painter();
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="2"><rect width="4" height="2"/></svg>"#;
    interp
        .run_source(
            &format!("create image \"I\"\nset the rect of image \"I\" to 0,0,4,2\nset the svgXML of image \"I\" to \"{}\"", svg.replace('"', "\" & quote & \"")),
            &mut host,
        )
        .unwrap();
    let image = interp.world.lookup_ref("image 1").unwrap();
    let mut drawn = Pixels::new(4, 2);
    drawn.rgba.iter_mut().for_each(|b| *b = 255);
    let bytes = RawCodec.encode_png(&drawn);
    interp
        .world
        .get_mut(image)
        .unwrap()
        .props
        .insert("text".to_string(), Value::from(bytes));
    interp
        .run_source(
            "put the svgXML of image \"I\" is not empty
choose eraser tool
set the eraser to 13
drag from 0,0 to 0,0
put the svgXML of image \"I\" is empty
put byteToNum(byte 1 of the alphaData of image \"I\") && byteToNum(byte 2 of the alphaData of image \"I\")
undo
put the svgXML of image \"I\" is not empty",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["true", "true", "0 255", "true"]);
}

#[test]
fn an_svg_not_yet_drawn_as_pixels_is_left_alone() {
    // PNT-3: with no pixels to paint on, the SVG is kept and a warning
    // says why, rather than painting over a picture that isn't there.
    let host = paint(
        "create image \"I\"
set the rect of image \"I\" to 0,0,4,2
set the svgXML of image \"I\" to \"<svg xmlns='http://www.w3.org/2000/svg' width='4' height='2'/>\"
choose pencil tool
drag from 1,1 to 1,1
put the svgXML of image \"I\" is not empty",
    );
    assert_eq!(host.out, ["true"]);
    assert!(host
        .warnings
        .iter()
        .any(|w| w.contains("SVG hasn't been drawn")));
}

#[test]
fn a_paint_drag_leaves_the_persons_mouse_as_it_is() {
    // PNT-14: a script painting while the button is held still sees it
    // down, where the person has it; a browse drag ends with it up.
    let (mut interp, mut host) = painter();
    interp.set_pointer(30, 40, true);
    interp
        .run_source(
            "create image \"I\"
set the rect of image \"I\" to 0,0,8,8
choose pencil tool
drag from 1,1 to 5,1
put the mouse && the mouseLoc
choose browse tool
drag from 1,1 to 5,1
put the mouse && the mouseLoc",
            &mut host,
        )
        .unwrap();
    assert_eq!(host.out, ["down 30,40", "up 5,1"]);
}

/// The page's reference for the current card, as the backend gives it.
fn this_card(interp: &mut Interpreter, host: &mut Capture) -> String {
    interp
        .run_source("put the long id of this card", host)
        .unwrap();
    host.out.pop().unwrap()
}

#[test]
fn a_stroke_is_shown_while_the_mouse_is_down_and_kept_on_release() {
    // PNT-15: an oval follows the mouse, larger then smaller, and nothing
    // is kept until the release paints it.
    let (mut interp, mut host) = painter();
    interp
        .run_source(
            "create image \"I\"
set the rect of image \"I\" to 10,10,30,30
set the filled to false
choose oval tool",
            &mut host,
        )
        .unwrap();
    let card = this_card(&mut interp, &mut host);
    let first = interp
        .paint_preview(&card, &[(12.0, 12.0), (28.0, 28.0)])
        .unwrap()
        .unwrap();
    assert_eq!(
        (first.width, first.height, first.rect),
        (20, 20, [10.0, 10.0, 20.0, 20.0])
    );
    assert_eq!(first.changed, [0, 0, 20, 20], "the whole picture first");
    assert!(first.image.as_deref().is_some_and(|r| r.contains("image")));
    let painted = |rgba: &[u8]| rgba.chunks(4).filter(|p| p[3] > 0).count();
    let big = painted(&first.rgba);
    assert!(big > 0);
    // Smaller: only the box the larger oval covered changes.
    let second = interp
        .paint_preview(&card, &[(12.0, 12.0), (18.0, 18.0)])
        .unwrap()
        .unwrap();
    assert_eq!(second.changed, [2, 2, 17, 17]);
    // Nothing kept yet.
    interp
        .run_source("put the text of image \"I\" is empty", &mut host)
        .unwrap();
    assert_eq!(host.out.pop().as_deref(), Some("true"));
    assert!(interp
        .paint_stroke(&card, &[(12.0, 12.0), (18.0, 18.0)], &mut host)
        .unwrap());
    interp
        .run_source("put the text of image \"I\" is empty", &mut host)
        .unwrap();
    assert_eq!(host.out.pop().as_deref(), Some("false"));
}

#[test]
fn a_sprayed_stroke_keeps_the_dots_it_showed() {
    // PNT-15: the release paints with the preview's random numbers.
    let (mut interp, mut host) = painter();
    interp
        .run_source(
            "create image \"I\"
set the rect of image \"I\" to 0,0,40,40
choose spray tool",
            &mut host,
        )
        .unwrap();
    let card = this_card(&mut interp, &mut host);
    let path = [(10.0, 10.0), (20.0, 15.0), (30.0, 30.0)];
    let shown = interp.paint_preview(&card, &path).unwrap().unwrap();
    assert!(interp.paint_stroke(&card, &path, &mut host).unwrap());
    interp
        .run_source("put the alphaData of image \"I\"", &mut host)
        .unwrap();
    let kept = host.out.pop().unwrap();
    let shown_alpha: Vec<u8> = shown.rgba.chunks(4).map(|p| p[3]).collect();
    // The output is text: each byte is one character.
    let kept: Vec<u8> = kept.chars().map(|c| c as u32 as u8).collect();
    assert!(shown_alpha.iter().any(|&a| a > 0));
    assert_eq!(kept, shown_alpha);
}

#[test]
fn no_preview_without_a_paint_tool() {
    let (mut interp, mut host) = painter();
    let card = this_card(&mut interp, &mut host);
    assert_eq!(interp.paint_preview(&card, &[(1.0, 1.0)]).unwrap(), None);
}

#[test]
fn a_press_where_there_is_no_image_makes_one_that_fits_the_paint() {
    // PNT-17 (maintainer, 2026-12-19): a press on an image paints in it,
    // even under another part; elsewhere the release makes an image as
    // large as the paint and 4 pixels more on every side.
    let (mut interp, mut host) = painter();
    interp
        .run_source(
            "create image \"One\"
set the rect of image \"One\" to 10,10,30,30
create button \"Over\"
set the rect of button \"Over\" to 10,10,30,30
choose pencil tool",
            &mut host,
        )
        .unwrap();
    let card = "card id 2".to_string();
    let mut tell = |interp: &mut Interpreter, code: &str| {
        host.out.clear();
        interp.run_source(code, &mut host).unwrap();
        host.out.join("|")
    };
    let count = "put the number of images";
    let mut quiet = Capture::default();
    // On the image, under the button, and off its edge: no new image.
    let on = [(20.0, 20.0), (60.0, 60.0)];
    assert!(interp.paint_stroke(&card, &on, &mut quiet).unwrap());
    assert_eq!(tell(&mut interp, count), "1");
    // Beside it, ending on it. While the mouse is down nothing is made.
    let beside = [(60.0, 50.0), (40.0, 50.0)];
    assert!(interp.paint_preview(&card, &beside).unwrap().is_some());
    assert_eq!(tell(&mut interp, count), "1");
    assert!(interp.paint_stroke(&card, &beside, &mut quiet).unwrap());
    let made = "put the number of images && the rect of image 2
put the alphaData of image 2 into tAlpha
put byteToNum(byte 4 * 29 + 4 of tAlpha) && byteToNum(byte 4 * 29 + 5 of tAlpha)";
    assert_eq!(tell(&mut interp, made), "2 36,46,65,55|0 255");
    // Again in the new one, whose margin takes the press.
    let again = [(37.0, 47.0), (38.0, 47.0)];
    assert!(interp.paint_stroke(&card, &again, &mut quiet).unwrap());
    assert_eq!(tell(&mut interp, count), "2");
    // The eraser has nothing to keep; undo takes the new image away.
    tell(&mut interp, "choose eraser tool");
    let empty = [(100.0, 100.0), (110.0, 100.0)];
    assert!(!interp.paint_stroke(&card, &empty, &mut quiet).unwrap());
    assert_eq!(
        tell(&mut interp, "undo\nundo\nput the number of images"),
        "1"
    );
}
