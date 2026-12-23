//! Zipped packages (PKG-18): `.xtpkg` and `.lce` archives load through
//! `load extension from file`, read in memory by this crate's zip reader
//! (ZIP-4 to ZIP-7). These run here, not in xt-core's own tests, because
//! the engine reaches the reader only when this crate is registered, as
//! `xt` and the web page do. The archives are built by the tests.

use std::collections::HashMap;
use xt_compress::zip;
use xt_core::{Host, Interpreter, Pending, XtError};

/// A host whose files are a map of paths to bytes.
#[derive(Default)]
struct Files {
    out: Vec<String>,
    files: HashMap<String, Vec<u8>>,
}

impl Host for Files {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        let (_, path) = xt_core::url_parts(url).unwrap();
        Pending::Ready(
            self.files
                .get(path)
                .cloned()
                .ok_or_else(|| XtError::new(format!("No file {path}"))),
        )
    }
    fn path_exists(&mut self, path: &str, folder: bool) -> Pending<bool> {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        Pending::Ready(if folder {
            self.files.keys().any(|k| k.starts_with(&prefix))
        } else {
            self.files.contains_key(path)
        })
    }
}

/// Run a script with the compression module registered.
fn run(files: &[(&str, Vec<u8>)], src: &str) -> Vec<String> {
    let mut host = Files::default();
    for (path, bytes) in files {
        host.files.insert(path.to_string(), bytes.clone());
    }
    let mut interp = Interpreter::new();
    xt_compress::register(&mut interp);
    interp.run_source(src, &mut host).unwrap();
    host.out
}

const MANIFEST: &str = "<package version=\"0.0\">
  <name>org.example.dial</name>
  <title>Dial</title>
  <version>0.2</version>
  <type>widget</type>
  <property name=\"turnAmount\" get=\"number\" set=\"number\"/>
  <metadata key=\"turnAmount.default\">15</metadata>
</package>
";

const LCDOC: &str = "Library: org.example.dial\r\n\r\nType: widget\r\n\r\nSummary: A dial.\r\n";

/// An installed extension's files, as an .lce holds them: at the top, or
/// in one folder named for it.
fn dial_files(folder: &str) -> Vec<(String, Vec<u8>)> {
    [
        ("manifest.xml", MANIFEST.as_bytes()),
        ("api.lcdoc", LCDOC.as_bytes()),
        ("module.2.lcm", b"LC\x02\x00org.example.dial".as_slice()),
        ("support/icon.png", b"\x89PNG".as_slice()),
        (
            "support/defaultscript.livecodescript",
            b"on mouseUp\nend mouseUp\n".as_slice(),
        ),
    ]
    .iter()
    .map(|(name, bytes)| (format!("{folder}{name}"), bytes.to_vec()))
    .collect()
}

fn zip_of(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let refs: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    zip::write(&refs)
}

#[test]
fn an_lce_loads_as_its_folder_does() {
    // PKG-18: the same record as the folder form (PKG-17), from the archive
    // in memory; its icon is named inside it; the .lcm is never run; a
    // .livecodescript that isn't a script-only library is left alone.
    let lce = zip_of(&dial_files(""));
    let out = run(
        &[("/x/org.example.dial.lce", lce)],
        "load extension from file \"/x/org.example.dial.lce\"
put the result
put packageInfo(\"org.example.dial\") into tI
put tI[\"title\"], tI[\"version\"], tI[\"format\"], tI[\"archive\"], tI[\"folder\"] is empty
put tI[\"icon\"]
put tI[\"module\"], tI[\"docs\"][\"library\"][\"summary\"]
create widget \"d\" as \"org.example.dial\"
put the turnAmount of widget \"d\"
unload extension \"org.example.dial\"
put the result is empty, the loadedPackages is empty",
    );
    assert_eq!(
        out,
        [
            "compiled LiveCode Builder code isn't run",
            "Dial,0.2,extension archive,/x/org.example.dial.lce,true",
            "/x/org.example.dial.lce/support/icon.png",
            "module.2.lcm,A dial.",
            "15",
            "true,true",
        ]
    );
}

#[test]
fn an_archive_whose_files_are_in_one_folder_loads_too() {
    // PKG-18: zipping a folder (Finder, `zip -r`) puts it inside.
    let lce = zip_of(&dial_files("org.example.dial/"));
    let out = run(
        &[("/x/dial.lce", lce)],
        "load extension from file \"/x/dial.lce\"
put the result
put packageInfo(\"org.example.dial\") into tI
put tI[\"icon\"]",
    );
    assert_eq!(
        out,
        [
            "compiled LiveCode Builder code isn't run",
            "/x/dial.lce/org.example.dial/support/icon.png",
        ]
    );
}

#[test]
fn an_xtpkg_loads_its_entry_script() {
    // PKG-18 with PKG-3, PKG-4: package.md and its entry script, from the
    // archive; the library's file is the archive, so `the effective
    // filename` points at it.
    let package_md = "---\nid: org.example.greet\nname: Greet\nversion: 1.0\nkind: library\nentry: greet.livecodescript\n---\nSays hello.\n";
    let script = "script \"org.example.greet\"\r\non extensionInitialize\r\n  put \"init\"\r\nend extensionInitialize\r\nfunction greet p\r\n  return \"hello\" && p\r\nend greet\r\n";
    let pkg = zip::write(&[
        ("package.md", package_md.as_bytes()),
        ("greet.livecodescript", script.as_bytes()),
    ]);
    let out = run(
        &[("/p/greet.xtpkg", pkg)],
        "load package from file \"/p/greet.xtpkg\"
put \"1:\" && the result
put greet(\"you\")
put packageInfo(\"org.example.greet\") into tI
put tI[\"title\"], tI[\"format\"], tI[\"description\"]
put the effective filename of stack \"org.example.greet\"",
    );
    assert_eq!(
        out,
        [
            "init",
            "1: ",
            "hello you",
            "Greet,package archive,Says hello.",
            "/p/greet.xtpkg/greet.livecodescript",
        ]
    );
}

#[test]
fn bad_archives_are_refused_with_the_reason() {
    // ZIP-5 to ZIP-7, through `the result`: not a zip, a name leaving the
    // folder, an encrypted manifest, no manifest; and no such file.
    let mut encrypted = zip::write(&[("manifest.xml", MANIFEST.as_bytes())]);
    // The encryption flag (bit 0) in both headers: the local one at 6, the
    // central one 8 into the directory.
    let cd = u32::from_le_bytes(
        encrypted[encrypted.len() - 6..encrypted.len() - 2]
            .try_into()
            .unwrap(),
    ) as usize;
    encrypted[6] |= 1;
    encrypted[cd + 8] |= 1;
    let out = run(
        &[
            ("/x/text.lce", b"not a zip at all, not one bit".to_vec()),
            ("/x/escape.lce", zip::write(&[("../manifest.xml", b"x")])),
            ("/x/secret.lce", encrypted),
            ("/x/empty.xtpkg", zip::write(&[("readme.txt", b"hi")])),
        ],
        "load extension from file \"/x/text.lce\"
put the result
load extension from file \"/x/escape.lce\"
put the result
load extension from file \"/x/secret.lce\"
put the result
load package from file \"/x/empty.xtpkg\"
put the result
load package from file \"/x/missing.xtpkg\"
put the result",
    );
    assert_eq!(
        out,
        [
            "can't read /x/text.lce: zip: this is not a zip archive",
            "can't read /x/escape.lce: zip: an entry's name would leave the archive's folder: ../manifest.xml",
            "can't read /x/secret.lce: zip: manifest.xml is encrypted and can't be read",
            "no package.md or manifest.xml in /x/empty.xtpkg",
            "no such file or folder: /x/missing.xtpkg",
        ]
    );
}

#[test]
fn the_zip_helpers_list_and_read() {
    // ZIP-4: xtZipEntries leaves folders out; xtZipEntry gives bytes, or
    // with "text" a `file:` url's text (return-linefeed as return).
    let data = zip::write(&[
        ("a/", b""),
        ("a/b.txt", b"one\r\ntwo"),
        ("c.bin", &[0, 255]),
    ]);
    let out = run(
        &[("/z.zip", data)],
        "put url \"binfile:/z.zip\" into z
put xtZipEntries(z)
put the number of lines of xtZipEntry(z, \"a/b.txt\", \"text\")
put length(xtZipEntry(z, \"a/b.txt\")), byteToNum(byte 2 of xtZipEntry(z, \"c.bin\"))",
    );
    assert_eq!(out, ["a/b.txt\nc.bin", "2", "8,255"]);
}

/// The maintainer's own Piano Widget, as OpenXTalk installed it (an .lce),
/// read in place and never copied: run with
/// `XT_PIANO_LCE=<path to org.openxtalk.widget.pianowidget.1.3.7.lce>`.
#[test]
fn the_maintainers_piano_lce_loads_as_the_piano() {
    let Ok(path) = std::env::var("XT_PIANO_LCE") else {
        return;
    };
    let bytes = std::fs::read(&path).unwrap();
    let names: Vec<String> = zip::entries(&bytes)
        .unwrap()
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert!(names.contains(&"manifest.xml".to_string()), "{names:?}");
    let out = run(
        &[("/lce/piano.lce", bytes)],
        "load extension from file \"/lce/piano.lce\"
put the result
put packageInfo(\"org.openxtalk.widget.pianowidget\") into tI
put tI[\"id\"], tI[\"kind\"], tI[\"version\"], tI[\"widget\"]
create widget \"p\" as \"org.openxtalk.widget.pianowidget\"
put word 1 of the name of widget \"p\", the lowOctave of widget \"p\"",
    );
    assert_eq!(
        out,
        [
            "compiled LiveCode Builder code isn't run",
            "org.openxtalk.widget.pianowidget,widget,1.3.7,drawn by the engine's own stand-in",
            "piano,1",
        ]
    );
}
