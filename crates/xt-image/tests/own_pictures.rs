//! QuickDraw pictures of one's own (IMG-22): every `.pict` and `.pct` file
//! in the folders `XT_PICT_DIRS` names (separated by `:`, as `PATH` is),
//! read where they are. Not run by default, as it needs files that aren't
//! in the repository (and mustn't be: they are other people's pictures).
//!
//! XT_PICT_DIRS="$HOME/Pictures/old" cargo test -p xt-image --test own_pictures -- --ignored --nocapture

use std::path::Path;
use xt_core::ImageCodec;

fn pictures(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            pictures(&path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pict") || e.eq_ignore_ascii_case("pct"))
        {
            out.push(path);
        }
    }
}

#[test]
#[ignore = "reads pictures outside the repository: set XT_PICT_DIRS"]
fn img_22_own_pictures_open() {
    let dirs = std::env::var("XT_PICT_DIRS").expect("set XT_PICT_DIRS to folders of pictures");
    let mut found = Vec::new();
    for dir in dirs.split(':').filter(|d| !d.is_empty()) {
        pictures(Path::new(dir), &mut found);
    }
    assert!(!found.is_empty(), "no .pict or .pct files in {dirs}");
    let mut failed = Vec::new();
    for path in &found {
        let bytes = std::fs::read(path).expect("readable");
        match (xt_image::kind(&bytes), xt_image::Codec.decode(&bytes)) {
            (Some(_), Ok(p)) => {
                let notes = xt_image::Codec.notes(&bytes);
                println!("{}: {} by {}; {notes:?}", path.display(), p.width, p.height);
            }
            (_, Err(e)) => failed.push(format!("{}: {e}", path.display())),
            (None, Ok(_)) => failed.push(format!("{}: not seen as a picture", path.display())),
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
