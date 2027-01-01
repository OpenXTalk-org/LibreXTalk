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

    /// For the tests of IMG-14: a "table" of the first pixel's color.
    fn colors(&self, bytes: &[u8]) -> Option<Vec<[u8; 3]>> {
        let [r, g, b, _] = self.decode(bytes).ok()?.get(0, 0);
        Some(vec![[r, g, b]])
    }

    fn with_colors(&self, bytes: &[u8], colors: &[Option<[u8; 3]>]) -> Option<Vec<u8>> {
        let mut p = self.decode(bytes).ok()?;
        if let Some(Some([r, g, b])) = colors.first() {
            p.set(0, 0, [*r, *g, *b, 255]);
        }
        Some(self.encode_png(&p))
    }

    fn encode_png(&self, p: &Pixels) -> Vec<u8> {
        let mut out = b"XTPX".to_vec();
        out.extend((p.width as u32).to_be_bytes());
        out.extend((p.height as u32).to_be_bytes());
        out.extend(&p.rgba);
        out
    }
}

pub(super) fn painter() -> (Interpreter, Capture) {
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
    // red, green, and blue. Setting it makes an image with no picture yet
    // solid, past the end of short data too, and keeps the alpha of one
    // that has a picture (2026-12-19).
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
put byteToNum(byte 1 of the alphaData of image \"I\") && byteToNum(byte 2 of the alphaData of image \"I\")
set the imageData of image \"I\" to tData
put byteToNum(byte 1 of the alphaData of image \"I\")
create image \"Short\"
set the rect of image \"Short\" to 0,0,2,1
set the imageData of image \"Short\" to byte 1 to 4 of tData
put byteToNum(byte 2 of the alphaData of image \"Short\")",
    );
    assert_eq!(host.out, ["8 0", "255 255", "128 255", "0 255", "0", "255"]);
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
        .paint_stroke(&card, &[(12.0, 12.0), (18.0, 18.0)], None, &mut host)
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
    assert!(interp.paint_stroke(&card, &path, None, &mut host).unwrap());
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
    assert!(interp.paint_stroke(&card, &on, None, &mut quiet).unwrap());
    assert_eq!(tell(&mut interp, count), "1");
    // Beside it, ending on it. While the mouse is down nothing is made.
    let beside = [(60.0, 50.0), (40.0, 50.0)];
    assert!(interp.paint_preview(&card, &beside).unwrap().is_some());
    assert_eq!(tell(&mut interp, count), "1");
    assert!(interp
        .paint_stroke(&card, &beside, None, &mut quiet)
        .unwrap());
    let made = "put the number of images && the rect of image 2
put the alphaData of image 2 into tAlpha
put byteToNum(byte 4 * 29 + 4 of tAlpha) && byteToNum(byte 4 * 29 + 5 of tAlpha)";
    assert_eq!(tell(&mut interp, made), "2 36,46,65,55|0 255");
    // Again in the new one, whose margin takes the press.
    let again = [(37.0, 47.0), (38.0, 47.0)];
    assert!(interp
        .paint_stroke(&card, &again, None, &mut quiet)
        .unwrap());
    assert_eq!(tell(&mut interp, count), "2");
    // The eraser has nothing to keep; undo takes the new image away.
    tell(&mut interp, "choose eraser tool");
    let empty = [(100.0, 100.0), (110.0, 100.0)];
    assert!(!interp
        .paint_stroke(&card, &empty, None, &mut quiet)
        .unwrap());
    assert_eq!(
        tell(&mut interp, "undo\nundo\nput the number of images"),
        "1"
    );
}

/// An image of 4 by 2 red pixels at 50,50.
const RED: &str = "create image \"Pic\"
set the rect of image \"Pic\" to 50,50,54,52
repeat 8 times
  put numToByte(0) & numToByte(255) & numToByte(0) & numToByte(0) after tD
  put numToByte(255) after tM
end repeat
set the imageData of image \"Pic\" to tD
set the alphaData of image \"Pic\" to tM
";

#[test]
fn crop_cuts_an_image_or_adds_clear_pixels_at_its_sides() {
    // IMG-9: the numbers OXT-Beyond 9.7.1 gives (observed 2026-12-19), its
    // locked image included. Nothing is scaled, and what is cut is gone.
    let host = paint(&format!(
        "{RED}crop image \"Pic\" to 51,50,53,52
put the rect of image \"Pic\" && the result && length(the imageData of image \"Pic\")
crop image \"Pic\" to 47,48,56,55
put the rect of image \"Pic\" && length(the imageData of image \"Pic\")
put the alphaData of image \"Pic\" into tA
put byteToNum(byte 1 of tA) && byteToNum(byte 2 * 9 + 5 of tA)
put 0 into tPainted
repeat with i = 1 to length(tA)
  if byteToNum(byte i of tA) > 0 then add 1 to tPainted
end repeat
put tPainted
set the lockLoc of image \"Pic\" to true
create button \"B\"
set the rect of button \"B\" to 40,40,70,70
crop image \"Pic\" to the rect of button \"B\"
put the rect of image \"Pic\""
    ));
    assert_eq!(
        host.out,
        [
            "51,50,53,52  16",
            "47,48,56,55 252",
            "0 255",
            "4",
            "40,40,70,70"
        ]
    );
}

#[test]
fn crop_says_what_it_cannot_do() {
    // IMG-9: each is an error, and the image stays as it was.
    let host = paint(&format!(
        "on crop pX
  put \"mine\" && pX
end crop
on try_ pRect
  try
    crop image \"Pic\" to pRect
  catch tError
    put tError
  end try
end try_
{RED}try_ \"1,2,3\"
try_ \"50,50,50,52\"
try_ \"0,0,100000,100000\"
try_ \"nan,0,10,10\"
put the rect of image \"Pic\"
create button \"B\"
try
  crop button \"B\" to 1,1,5,5
catch tError
  put tError
end try
create image \"File\"
set the filename of image \"File\" to \"a.png\"
try
  crop image \"File\" to 1,1,5,5
catch tError
  put char 1 to 30 of tError
end try
crop 7"
    ));
    assert_eq!(
        host.out,
        [
            "crop: \"1,2,3\" is not left,top,right,bottom",
            "crop: an image can't be 0 by 2 pixels",
            "crop: an image can't be 100000 by 100000 pixels",
            "crop: an image can't be NaN by 10 pixels",
            "50,50,54,52",
            "crop: that object is not an image",
            "crop: this image shows a file;",
            "mine 7"
        ]
    );
}

#[test]
fn an_images_handle_dragged_with_option_adds_room_to_paint() {
    // EDM-14: the paint stays where it is, and undo and redo take back and
    // make again both the size and the picture.
    let (mut interp, mut host) = painter();
    interp
        .run_source(
            &format!("{RED}set the grid to false\nchoose pointer tool\nselect image \"Pic\""),
            &mut host,
        )
        .unwrap();
    let event = crate::EditEvent::Resize {
        control: "image id 3 of stack id 1".to_string(),
        handle: "nw".to_string(),
        dx: -6.0,
        dy: -3.0,
        crop: true,
    };
    assert!(interp.edit_event("card id 2", event, false).unwrap());
    interp.run(&mut host).unwrap();
    let show = "put the rect of image \"Pic\" into tShow
put the alphaData of image \"Pic\" into tA
put 0 into tPainted
repeat with i = 1 to length(tA)
  if byteToNum(byte i of tA) > 0 then add 1 to tPainted
end repeat
put tShow && tPainted && byteToNum(the last byte of tA)";
    interp
        .run_source(&format!("{show}\nundo\n{show}\nredo\n{show}"), &mut host)
        .unwrap();
    assert_eq!(
        host.out,
        [
            "44,47,54,52 8 255",
            "50,50,54,52 8 255",
            "44,47,54,52 8 255"
        ]
    );
}

/// An image 40 by 20 whose left half is painted, shown at 80 by 40.
const HALF: &str = "create image \"A\"
set the rect of image \"A\" to 0,0,40,20
put empty into tAlpha
repeat 20
  repeat with x = 1 to 40
    if x <= 20 then put numToByte(255) after tAlpha else put numToByte(0) after tAlpha
  end repeat
end repeat
set the alphaData of image \"A\" to tAlpha
set the rect of image \"A\" to 50,50,130,90
";

#[test]
fn the_angle_of_an_image_shows_it_turned_and_changes_no_pixels() {
    // IMG-19: counterclockwise, about the middle, the rect grown to fit;
    // back at 0 it has the size the person gave it (a choice; OpenXTalk
    // goes back to the picture's own, observed 2026-12-19).
    let host = paint(&format!(
        "{ROW}{HALF}put the angle of image \"A\"
put the text of image \"A\" into tBefore
set the angle of image \"A\" to 90
put the angle of image \"A\" && the rect of image \"A\"
put paintedRow(\"A\", 10) & return & paintedRow(\"A\", 70) into tRows
put (char 1 of line 1 of tRows) & (char 1 of line 2 of tRows) && the length of the imageData of image \"A\"
set the angle of image \"A\" to 45
put the rect of image \"A\"
set the angle of image \"A\" to 0
put the rect of image \"A\" && (the text of image \"A\" is tBefore)
repeat with i = 1 to 60
  set the angle of image \"A\" to i * 6 + 3
end repeat
set the angle of image \"A\" to 360
put the angle of image \"A\" && the rect of image \"A\"
set the angle of image \"A\" to 400
put the angle of image \"A\"
set the angle of image \"A\" to -30
put the angle of image \"A\""
    ));
    assert_eq!(
        host.out,
        [
            "0",
            "90 70,30,110,110",
            ".# 12800",
            "48,28,133,113",
            "50,50,130,90 true",
            "0 50,50,130,90",
            "40",
            "330",
        ]
    );
    let (mut interp, mut host) = painter();
    let bad = format!("{HALF}set the angle of image \"A\" to \"left\"");
    let error = interp.run_source(&bad, &mut host).unwrap_err();
    assert!(
        error.message.contains("number of degrees"),
        "{}",
        error.message
    );
}

#[test]
fn a_turned_image_can_be_resized_locked_and_painted_in() {
    // IMG-19: a resize while it is turned stays when it is turned back; a
    // locked one keeps its rect; changed pixels are the ones shown.
    let host = paint(&format!(
        "{ROW}{HALF}set the angle of image \"A\" to 90
set the rect of image \"A\" to 70,30,90,70
set the angle of image \"A\" to 0
put the rect of image \"A\"
set the lockLoc of image \"A\" to true
set the angle of image \"A\" to 90
put the rect of image \"A\" && the length of the alphaData of image \"A\"
set the lockLoc of image \"A\" to false
set the angle of image \"A\" to 0
set the rect of image \"A\" to 0,0,40,20
set the angle of image \"A\" to 90
put the rect of image \"A\"
set the alphaData of image \"A\" to the alphaData of image \"A\"
put the angle of image \"A\" && the rect of image \"A\"
put paintedRow(\"A\", 5)
put paintedRow(\"A\", 35)"
    ));
    assert_eq!(
        host.out,
        [
            "60,40,100,60",
            "60,40,100,60 800",
            "10,-10,30,30",
            "0 10,-10,30,30",
            "....................",
            "####################",
        ]
    );
}

#[test]
fn flip_and_rotate_turn_an_images_pixels() {
    // IMG-10, IMG-11: the numbers OXT-Beyond 9.7.1 gives (2026-12-19).
    // Positive degrees turn counterclockwise; a locked image keeps its rect.
    let host = paint(
        "repeat with i = 1 to 8
  put numToByte(0) & numToByte(i * 20) & numToByte(0) & numToByte(0) after tD
end repeat
create image \"A\"
set the rect of image \"A\" to 50,50,54,52
set the imageData of image \"A\" to tD
flip image \"A\" horizontal
put byteToNum(byte 2 of the imageData of image \"A\") & the result
flip image \"A\" vertical
put byteToNum(byte 2 of the imageData of image \"A\")
set the imageData of image \"A\" to tD
rotate image \"A\" by 90
put the rect of image \"A\" && byteToNum(byte 2 of the imageData of image \"A\") & the result
rotate image \"A\" by -90
put the rect of image \"A\" && (the imageData of image \"A\" is tD)
set the lockLoc of image \"A\" to true
rotate image \"A\" by 90
put the rect of image \"A\" && byteToNum(byte 1 of the alphaData of image \"A\")
choose pointer tool
select image \"A\"
set the imageData of image \"A\" to tD
flip vertical
put byteToNum(byte 2 of the imageData of image \"A\")
rotate by 180
put byteToNum(byte 2 of the imageData of image \"A\")",
    );
    assert_eq!(
        host.out,
        [
            "80",
            "160",
            "51,49,53,53 80",
            "50,50,54,52 true",
            "50,50,54,52 0",
            "100",
            "80"
        ]
    );
}

#[test]
fn flip_and_rotate_say_what_they_cannot_do() {
    // IMG-10, IMG-11; handlers with their names still work.
    let host = paint(
        "on flip pX
  put \"my flip\" && pX
end flip
on rotate pX
  put \"my rotate\" && pX
end rotate
create button \"B\"
create image \"I\"
try
  flip button \"B\" vertical
catch e
  put e
end try
try
  rotate image \"I\" by \"x\"
catch e
  put e
end try
select empty
try
  rotate by 90
catch e
  put e
end try
flip 1
rotate 2",
    );
    assert_eq!(
        host.out,
        [
            "flip: that object is not an image",
            "rotate: \"x\" is not a number of degrees",
            "rotate: no image is selected",
            "my flip 1",
            "my rotate 2"
        ]
    );
}

#[test]
fn the_colors_of_an_image_without_a_table() {
    // IMG-14: none to give, and an error to set; the eight colors of any
    // other part are as before (CLR-6).
    let host = paint(
        "create image \"I\"
put \"[\" & the colors of image \"I\" & \"]\"
try
  set the colors of image \"I\" to \"red\"
catch tError
  put char 1 to 31 of tError
end try
create button \"B\"
set the colors of button \"B\" to \"red\"
put line 1 of the colors of button \"B\" && the number of lines of the effective colors of button \"B\"",
    );
    assert_eq!(host.out, ["[]", "This image's picture has no tab", "red 8"]);
}

#[test]
fn undo_takes_back_an_images_new_colors_while_editing() {
    // IMG-14: with the pointer tool, as a swatch list does it; in browse, a
    // script that cycles colors leaves undo alone.
    let host = paint(&format!(
        "{RED}choose browse tool
set the colors of image \"Pic\" to \"0,0,9\"
choose pointer tool
set the colors of image \"Pic\" to \"green\"
put the colors of image \"Pic\"
undo
put the colors of image \"Pic\"
undo
put the colors of image \"Pic\"
redo
put the colors of image \"Pic\""
    ));
    assert_eq!(host.out, ["0,255,0", "0,0,9", "0,0,9", "0,255,0"]);
}

#[test]
fn snapshots_say_what_they_cannot_do() {
    // SNP-1: checked before anything is drawn; a program that draws nothing
    // says so; handlers named export and import still work.
    let host = paint(
        "on export pX
  put \"mine\" && pX
end export
on try_ pRect, pSize
  try
    export snapshot from rect pRect of button \"B\" at size pSize to tPicture
  catch tError
    put tError
  end try
end try_
create button \"B\"
set the rect of button \"B\" to 10,10,70,30
try_ \"0,0,10,10\", \"5,5\"
try_ \"1,2\", \"5,5\"
try_ \"0,0,20,20\", \"5\"
try_ \"0,0,20,20\", \"90000,90000\"
try_ \"0,0,20,20\", \"5,5\"
put 3 into snapshot
export snapshot",
    );
    assert_eq!(
        host.out,
        [
            "snapshot: the rectangle is empty, or has nothing of the object in it",
            "snapshot: \"1,2\" is not left,top,right,bottom",
            "snapshot: \"5\" is not width,height",
            "snapshot: the image is too big to make",
            "This program doesn't draw stacks, so it can't take a snapshot",
            "mine 3"
        ]
    );
}

#[test]
fn a_moving_picture_is_at_the_frame_for_the_time() {
    // IMG-15: frames of 200, 100 (written as none), and 300 ms.
    let mut p = crate::paint::Playing {
        delays: vec![20, 0, 30],
        from: 0,
        repeat: -1,
        palindrome: false,
    };
    let at = |p: &crate::paint::Playing, times: &[u64]| -> Vec<usize> {
        times.iter().map(|t| p.at(*t)).collect()
    };
    assert_eq!(
        at(&p, &[0, 199, 200, 299, 300, 599, 600]),
        [0, 0, 1, 1, 2, 2, 0]
    );
    p.palindrome = true;
    assert_eq!(p.order(), [0, 1, 2, 1]);
    p.palindrome = false;
    p.from = 2;
    assert_eq!(at(&p, &[0, 300, 500, 600]), [2, 0, 1, 2]);
    // Twice through, then it stays at the last one.
    p.repeat = 1;
    assert_eq!(at(&p, &[1199, 1200, 99999]), [1, 1, 1]);
    p.repeat = 0;
    assert_eq!(at(&p, &[0, 99999]), [2, 2]);
}

#[test]
fn the_bucket_fills_what_touches_in_one_color() {
    // PNT-18: inside a rectangle, then around it; corners alone don't
    // touch; with no image under a press, nothing is made.
    let source = "create image \"Pic\"
set the rect of image \"Pic\" to 0,0,6,6
set the brushColor to \"255,0,0\"
choose rectangle tool
drag from 1,1 to 4,4
choose bucket tool
drag from 2,2 to 3,3
on dots
  local tAlpha, tData, tShow
  put the alphaData of image \"Pic\" into tAlpha
  put the imageData of image \"Pic\" into tData
  repeat with i = 1 to 36
    if byteToNum(byte i of tAlpha) is 0 then
      put \".\" after tShow
    else if byteToNum(byte i * 4 - 2 of tData) is 255 then
      put \"R\" after tShow
    else
      put \"#\" after tShow
    end if
    if i mod 6 is 0 then put \"/\" after tShow
  end repeat
  put tShow
end dots
dots
drag from 0,0 to 0,0
dots";
    let host = paint(source);
    assert_eq!(
        host.out,
        [
            "....../.####./.#RR#./.#RR#./.####./....../",
            "RRRRRR/R####R/R#RR#R/R#RR#R/R####R/RRRRRR/"
        ]
    );
}

#[test]
fn the_select_tool_moves_flips_and_rotates_pixels() {
    // PNT-21: a red dot at 1,1 is chosen with what is around it, moved over
    // a blue one and on again, which leaves the blue one as it was.
    let host = paint(
        "on dots
  local tA, tD, tShow
  put the alphaData of image \"Pic\" into tA
  put the imageData of image \"Pic\" into tD
  repeat with i = 1 to 32
    if byteToNum(byte i of tA) is 0 then
      put \".\" after tShow
    else if byteToNum(byte i * 4 - 2 of tD) is 255 then
      put \"R\" after tShow
    else
      put \"B\" after tShow
    end if
    if i mod 8 is 0 then put \"/\" after tShow
  end repeat
  put tShow
end dots
create image \"Pic\"
set the rect of image \"Pic\" to 10,10,18,14
choose pencil tool
set the penColor to \"255,0,0\"
drag from 11,11 to 11,11
set the penColor to \"0,0,255\"
drag from 15,11 to 15,11
choose select tool
drag from 10,10 to 12,12
drag from 10,10 to 14,10
dots
drag from 14,10 to 16,10
dots
flip horizontal
dots
rotate by 90
dots
undo
dots
try
  flip vertical
catch e
  put e
end try",
    );
    assert_eq!(
        host.out,
        [
            "......../.....R../......../......../",
            "......../.....B.R/......../......../",
            "......../.....BR./......../......../",
            "......../.....B.R/......../......../",
            "......../.....BR./......../......../",
            "flip: no image is selected"
        ]
    );
}

#[test]
fn brush_hardness_is_a_paint_setting_from_0_to_100() {
    // PNT-25: 100 (the hard edge) by default, any whole number 0 to 100.
    assert_eq!(
        run("put the brushHardness\nset the brushHardness to 0\nput the brushHardness\nset the brushHardness to 40\nput the brushHardness"),
        vec!["100", "0", "40"]
    );
    run_err("set the brushHardness to 101");
}

#[test]
fn brush_spacing_and_opacity_are_paint_settings() {
    // PNT-26: 25 by default, 1 to 200. PNT-27: 100 by default, 0 to 100.
    assert_eq!(
        run("put the brushSpacing\nset the brushSpacing to 200\nput the brushSpacing\nput the brushOpacity\nset the brushOpacity to 50\nput the brushOpacity"),
        vec!["25", "200", "100", "50"]
    );
    run_err("set the brushSpacing to 0");
    run_err("set the brushSpacing to 201");
    run_err("set the brushOpacity to 101");
}

/// The paint selection's box and outline as the page gets them (PNT-28).
fn selection_of(interp: &Interpreter) -> (String, String) {
    let view = crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
    let field = |name: &str| {
        let key = format!("\"{name}\":\"");
        view.find(&key)
            .map(|i| {
                let rest = &view[i + key.len()..];
                rest[..rest.find('"').unwrap_or(0)].to_string()
            })
            .unwrap_or_default()
    };
    (field("paintSelection"), field("paintSelectionPath"))
}

const L_SHAPE: &str = "create image \"Pic\"
set the rect of image \"Pic\" to 0,0,40,40
set the filled to true
choose rectangle tool
drag from 10,10 to 20,30
drag from 10,20 to 30,30
choose lasso tool
";

/// A loop the person draws with the lasso, from its corners.
fn lasso(interp: &mut Interpreter, host: &mut Capture, corners: &[(f64, f64)]) -> bool {
    let card = this_card(interp, host);
    interp.paint_stroke(&card, corners, None, host).unwrap()
}

const LOOP: [(f64, f64); 4] = [(2.0, 2.0), (38.0, 2.0), (38.0, 38.0), (2.0, 38.0)];

#[test]
fn the_lasso_snaps_inward_round_what_is_painted() {
    // PNT-28: a loop drawn far round an L of paint (the rectangle tool
    // paints its end pixels, so it is 21 pixels across) chooses only the L, as
    // HyperCard's lasso hugs what it goes round; the outline is the L's.
    let (mut interp, mut host) = painter();
    interp
        .run_source(L_SHAPE, &mut host)
        .expect("script should run");
    assert!(lasso(&mut interp, &mut host, &LOOP));
    let (rect, path) = selection_of(&interp);
    assert_eq!(rect, "10,10,31,31");
    assert_eq!(path, "M0 0L11 0L11 10L21 10L21 21L0 21Z");
    // Dragged from inside the L, the box moves and the outline with it.
    interp
        .run_source("drag from 12,25 to 17,25", &mut host)
        .expect("script should run");
    let (rect, moved) = selection_of(&interp);
    assert_eq!(rect, "15,10,36,31");
    assert_eq!(moved, path);
}

#[test]
fn the_lasso_with_the_option_key_keeps_the_shape_drawn() {
    // PNT-28: with Option, the whole loop is chosen, blank space too, as
    // in HyperCard.
    let (mut interp, mut host) = painter();
    interp
        .run_source(L_SHAPE, &mut host)
        .expect("script should run");
    let option = crate::interp::Modifiers {
        option: true,
        ..Default::default()
    };
    interp.set_keys(option, Vec::new());
    assert!(lasso(&mut interp, &mut host, &LOOP));
    let (rect, path) = selection_of(&interp);
    assert_eq!(rect, "2,2,38,38");
    assert_eq!(path, "M0 0L36 0L36 36L0 36Z");
}

#[test]
fn a_lasso_round_only_blank_space_chooses_nothing() {
    // PNT-28: nothing inside to hug.
    let (mut interp, mut host) = painter();
    interp
        .run_source(L_SHAPE, &mut host)
        .expect("script should run");
    let blank = [(32.0, 2.0), (38.0, 2.0), (38.0, 8.0), (32.0, 8.0)];
    assert!(!lasso(&mut interp, &mut host, &blank));
    assert_eq!(selection_of(&interp), (String::new(), String::new()));
}

#[test]
fn the_select_tool_still_chooses_a_box() {
    // PNT-21 and PNT-28: the box has no outline of its own.
    let (mut interp, mut host) = painter();
    let src = format!("{L_SHAPE}choose select tool\ndrag from 2,2 to 38,38\n");
    interp
        .run_source(&src, &mut host)
        .expect("script should run");
    assert_eq!(
        selection_of(&interp),
        ("2,2,38,38".to_string(), String::new())
    );
}

/// How many pixels of an image are partly clear, and how many whole.
const ALPHAS: &str = r##"
function alphaCounts pImage
  put the alphaData of image pImage into tAlpha
  put 0 into tPart
  put 0 into tWhole
  repeat with i = 1 to the length of tAlpha
    put byteToNum(byte i of tAlpha) into a
    if a = 255 then add 1 to tWhole
    else if a > 0 then add 1 to tPart
  end repeat
  return tPart && tWhole
end alphaCounts
"##;

#[test]
fn a_tonal_brush_paints_partly_covered_pixels() {
    // PNT-29: libreXTalk's chalk (210001) leaves pixels between clear and
    // whole; MetaCard's brushes (1 to 36) stay whole or clear.
    let host = paint(&format!(
        "{ALPHAS}
set the width of this stack to 80
set the height of this stack to 40
choose brush tool
set the brush to 210001
drag from 10,20 to 60,20
put word 1 of alphaCounts(1) > 0
put the brush
delete image 1
set the brush to 8
drag from 10,20 to 60,20
put word 1 of alphaCounts(1)"
    ));
    assert_eq!(host.out, ["true", "210001", "0"]);
}

#[test]
fn every_tonal_brush_paints_and_the_eraser_takes_part_away() {
    // PNT-29: each of the twelve paints; a tonal eraser leaves pixels it
    // only partly covers partly there.
    let host = paint(&format!(
        "{ALPHAS}
set the width of this stack to 60
set the height of this stack to 60
choose brush tool
repeat with n = 210001 to 210012
  set the brush to n
  drag from 10,30 to 50,30
  if word 1 of alphaCounts(the number of images) is 0 then put \"flat\" && n
  delete image (the number of images)
end repeat
set the brush to 4
drag from 0,30 to 59,30
choose eraser tool
set the eraser to 210007
drag from 30,30 to 31,30
put word 1 of alphaCounts(1) > 0"
    ));
    assert_eq!(host.out, ["true"]);
}

#[test]
fn an_image_brush_paints_by_its_alpha_or_its_grays() {
    // PNT-29: a picture with part-clear pixels paints that much; an opaque
    // one paints by how dark each pixel is (white nothing, black all).
    let host = paint(&format!(
        "{ALPHAS}
set the width of this stack to 60
set the height of this stack to 40
-- Ids 1 to 36 are MetaCard's brushes, so the brush image needs a larger
-- one; an id can't be set, so parts are made and deleted first.
repeat 40
  create button
  delete button 1
end repeat
create image \"Gray\"
set the rect of image \"Gray\" to 0,0,4,4
put empty into tData
repeat 16
  put numToByte(255) & numToByte(128) & numToByte(128) & numToByte(128) after tData
end repeat
set the imageData of image \"Gray\" to tData
-- The test's picture files aren't PNGs, so the middle is said.
set the hotSpot of image \"Gray\" to 2,2
choose brush tool
set the brush to the id of image \"Gray\"
drag from 20,20 to 40,20
put alphaCounts(the number of images)"
    ));
    let counts: Vec<&str> = host.out[0].split(' ').collect();
    assert!(counts[0].parse::<i64>().unwrap() > 0, "{:?}", host.out);
    assert_eq!(counts[1], "0", "a mid gray covers half: {:?}", host.out);
}

#[test]
fn brush_pattern_paints_its_picture_tiled() {
    // PNT-30: the pattern's pixels, from the image's top left, in place of
    // the brushColor; its clear pixels leave the picture alone.
    let host = paint(&format!(
        "{ROW}
set the width of this stack to 40
set the height of this stack to 20
create image \"Stripes\"
set the rect of image \"Stripes\" to 0,0,2,1
set the imageData of image \"Stripes\" to numToByte(255) & numToByte(255) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0)
set the alphaData of image \"Stripes\" to numToByte(255) & numToByte(0)
create image \"Canvas\"
set the rect of image \"Canvas\" to 0,0,40,20
set the brushPattern to the id of image \"Stripes\"
set the brush to 16
choose brush tool
drag from 4,10 to 30,10
put char 5 to 30 of paintedRow(\"Canvas\", 10)
put byteToNum(byte 4 * (10 * 40 + 6) + 2 of the imageData of image \"Canvas\")"
    ));
    assert_eq!(host.out, ["#.#.#.#.#.#.#.#.#.#.#.#.#.", "255"]);
}

#[test]
fn slices_turn_a_line_drawn_with_shift() {
    // PNT-31: 16 by default (OXT's Dictionary); with Shift down a line
    // goes to the nearest angle, here level, at 4 slices.
    let host = paint(&format!(
        "{ROW}
set the width of this stack to 40
set the height of this stack to 20
put the slices
set the slices to 4
choose line tool
drag from 2,10 to 30,13 with shiftKey
put paintedRow(1, 10)
put paintedRow(1, 13)"
    ));
    assert_eq!(host.out[0], "16");
    assert!(host.out[1].matches('#').count() > 20, "{:?}", host.out);
    assert!(!host.out[2].contains('#'), "{:?}", host.out);
    run_err("set the slices to 1");
}

#[test]
fn brush_svg_draws_a_brush_in_a_color() {
    // PNT-32: a tonal brush with steps of cover, a whole one with none,
    // and nothing for a number that is no brush.
    assert_eq!(
        run("put brushSVG(210007, \"255,0,0\") contains \"fill='rgb(255,0,0)'\"\nput brushSVG(210007) contains \"fill-opacity='0.53'\"\nput brushSVG(4) contains \"fill-opacity='1.00'\" and brushSVG(4) contains \"fill='black'\"\nput brushSVG(99999) is empty"),
        vec!["true", "true", "true", "true"]
    );
}

#[test]
fn browse_lets_go_of_what_the_select_tool_chose() {
    // EDM-15: it isn't chosen again when the select tool is.
    let host = paint(
        "create image \"Pic\"
set the rect of image \"Pic\" to 10,10,18,14
choose pencil tool
drag from 11,11 to 11,11
choose select tool
drag from 10,10 to 12,12
put the selectedImage is empty
choose browse tool
choose select tool
put the selectedImage is empty",
    );
    assert_eq!(host.out, ["false", "true"]);
}

/// What the page is given to draw the named control with.
fn src_of(interp: &Interpreter, name: &str, key: &str) -> String {
    let view = crate::json::to_json(&interp.view().unwrap(), crate::json::Layout::Minified, None);
    let at = view.find(&format!("\"name\":\"{name}\"")).expect(name);
    // The control's own description is from the `ref` before its name to
    // the one after.
    let from = view[..at].rfind("\"ref\":").unwrap();
    let to = view[at..].find("\"ref\":").map_or(view.len(), |n| at + n);
    let part = &view[from..to];
    let Some(at) = part.find(&format!("\"{key}\":\"data:")) else {
        return String::new();
    };
    let data = &part[at + key.len() + 4..];
    let data = &data[..data.find('"').unwrap()];
    let (_, encoded) = data.split_once("base64,").unwrap();
    String::from_utf8_lossy(&crate::base64::decode(encoded).unwrap()).into_owned()
}

#[test]
fn two_1_line_art_is_drawn_in_the_objects_colors() {
    let (mut interp, mut host) = painter();
    let source = r##"set the stackAppearance of this stack to "light"
create image "Art"
set the svgXML of image "Art" to "<svg><path fill='#fff' d='M0,0h9v9z'/><path d='M0,0h9'/></svg>"
create button "Btn"
set the icon of button "Btn" to the id of image "Art""##;
    interp.run_source(source, &mut host).unwrap();
    // Off until asked for, so an image in an OpenXTalk stack looks as it did.
    assert!(src_of(&interp, "Art", "src").contains("fill='#fff'"));
    interp
        .run_source("set the followColors of image \"Art\" to true", &mut host)
        .unwrap();
    let art = src_of(&interp, "Art", "src");
    assert!(art.contains("fill=\"#1D1D1F\""), "{art}");
    assert!(art.contains("fill='#FFFFFF'"), "{art}");
    // TWO-2: the pixels to make of it are its own.
    assert!(src_of(&interp, "Art", "drawSrc").contains("fill='#fff'"));

    // The dark look, with no script.
    interp
        .run_source(
            "set the stackAppearance of this stack to \"dark\"",
            &mut host,
        )
        .unwrap();
    let art = src_of(&interp, "Art", "src");
    assert!(art.contains("fill=\"#ECECF0\""), "{art}");
    assert!(art.contains("fill='#1E1E20'"), "{art}");

    // An icon takes its button's colors: the face it is drawn on, or what
    // is under a button without one.
    let icon = src_of(&interp, "Btn", "icon");
    assert!(icon.contains("fill='#3A3A3E'"), "{icon}");
    interp
        .run_source("set the opaque of button \"Btn\" to false", &mut host)
        .unwrap();
    let icon = src_of(&interp, "Btn", "icon");
    assert!(icon.contains("fill='#1E1E20'"), "{icon}");
    interp
        .run_source(
            "set the colors of button \"Btn\" to \"red\" & return & \"yellow\"\n\
             put the svgXML of image \"Art\" contains \"#fff\"\n\
             put the icon of button \"Btn\" is the id of image \"Art\"",
            &mut host,
        )
        .unwrap();
    let icon = src_of(&interp, "Btn", "icon");
    assert!(icon.contains("fill=\"#FF0000\""), "{icon}");
    assert!(icon.contains("fill='#FFFF00'"), "{icon}");
    assert!(src_of(&interp, "Art", "src").contains("#1E1E20"));
    // TWO-2: what the image holds never changes.
    assert_eq!(host.out, ["true", "true"]);
    // `the colors` is built for every object, so there is no WRN-2 about it.
    assert!(host.warnings.is_empty(), "{:?}", host.warnings);
}

#[test]
fn two_2_pixels_read_as_they_are_however_they_are_drawn() {
    let (mut interp, mut host) = painter();
    let source = r##"create image "Dot"
set the rect of image "Dot" to 0,0,1,1
set the imageData of image "Dot" to numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0)
set the alphaData of image "Dot" to numToByte(255)
set the followColors of image "Dot" to true
set the foreColor of image "Dot" to "red"
put byteToNum(byte 2 of the imageData of image "Dot") && xtIsLineArt(the text of image "Dot")
put xtIsLineArt("<svg><path fill='gray'/></svg>") && xtIsLineArt("<svg><path/></svg>") && xtIsLineArt(empty)"##;
    interp.run_source(source, &mut host).unwrap();
    assert_eq!(host.out, ["0 true", "false true false"]);
}
