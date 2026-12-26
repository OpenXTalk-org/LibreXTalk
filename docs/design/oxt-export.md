# Exporting stacks as `.oxtstack` (OpenXTalk and LiveCode, the newest format that carries widgets)

Status: **design, not built** (written 2026-12-22). This is step 4 of `docs/design/oxt-import.md` section 4 and the export half of CLAUDE.md 5.12. Importing format 7000 is built (`crates/xt-stackfile/src/oxt.rs`); writing objects for the clipboard is built (`oxt_write.rs`, CPY-11). Writing a whole stack is not.

## 1. Goal

Save any libreXTalk stack as an `.oxtstack` file that OpenXTalk Beyond opens, in **the newest stack format version that carries widgets and SVG compile data** (the maintainer says version 8 or 9; see section 2a), with libreXTalk's stand-ins for widgets turned back into real OXT widgets (section 3a). Never drop anything silently: the maintainer sees what will be lost or changed **before** the file is written, and the same report is kept for scripts.

## 2. Scope

In scope:
- Write the **newest format version that carries widgets** (section 2a). Format 7000 is the version of every sample in `tools/OXTStackSamples/` (copies the tests use are in `crates/xt-stackfile/tests/oxt/`) and stays as an older target, where widgets are reported as degraded or dropped. 8100 is what the clipboard writer already writes.
- Substacks: the importer keeps them, so the writer writes each one as a stack record after the mainstack's, as OXT does.
- The stack record (name, rect, title as `label`, menubar, resizable, font table, script), cards with their `OT_PTR` lists, backgrounds as shared groups, groups and their children, buttons, fields (plain text; see styled text below), scrollbars, images (embedded PNG, GIF, JPEG bytes as they are), graphics, players, audio and video clips, colors and color names, custom property sets, and scripts.
- A writer for each kind that is the inverse of its reader in `oxt.rs`, **reusing the control writers in `oxt_write.rs`** where the record is the same (the clipboard writes the same control records, in the newest form; check what differs for 7000 before reusing).

Out of scope for the first pass (report them as dropped, do not guess):
- Formats below 7000, and MetaCard.
- Behaviors, encrypted stacks, EPS, magnify and color palettes, widgets with no OpenXTalk equivalent.
- Styled text runs, if the field writer cannot yet write runs losslessly: write plain text and report the runs as degraded.

## 2a. Which version

The maintainer says OpenXTalk's stack format versions 8 and 9 are the ones that support widgets, compiled SVG data, and so on. The code and docs so far know 7000 (stack samples) and 8100 (the clipboard form, and a widget's record), nothing newer. So:

1. Find the exact header strings and version numbers from `The OXT stack file formats.pdf` and from `oxt.rs` (`is_binary`, what the reader accepts and refuses). Write down what each version adds (widget records, SVG data, unicode text, and so on) in `docs/design/oxt-import.md`.
2. Ask the maintainer to save a few stacks in OpenXTalk Beyond, **one widget each** (SVG icon, a segmented control, a nav bar, a tree view, a color swatch, a line graph), one property changed at a time like `tools/oxt-samples.livecodescript`, and keep them in `tools/OXTStackSamples/`. Until those exist, do not guess a widget's layout.
3. Make the target version a parameter: `write_stack(stack, Version::Newest)`, with 7000 as the older choice. The default is the newest version the samples prove.
4. The reader must read what the writer writes; if it refuses the new version today, teach it first (that is import work worth having on its own).

## 3a. Widgets: stand-ins back to real OXT widgets

libreXTalk has its own parts that stand in for OXT widgets, declared with `kind "com.livecode.widget.xxx"` in `crates/xt-core/src/stdlib/parts.xt`: `svgIcon` (`com.livecode.widget.svgpath`), `browser`, `gradientRampEditor`, `arrayEditor` (`com.livecode.widget.treeview`), and the others the Tools palette lists (color swatch, header bar, line graph, nav bar, segmented, spinner, switch button, tile). Import turns a widget into the stand-in part; export must do the reverse.

- **Mapping table:** one entry per stand-in: its `kind` string, the OXT widget's property array (names, order, and value types exactly as OXT stores them), and how each libreXTalk property maps into that array and back. A property with no home in the array is reported; an array entry the stand-in cannot hold is kept as a custom property so a later export can write it back (round trip first).
- **SVG icon**, already known from the clipboard writer (`docs/design/oxt-import.md` 3j): the array holds `hilited`, `flip vertically`, `maintain aspect ratio`, `angle`, `svg path`, `fillRule`, `iconPresetName`. Reuse that writer.
- **SVG compile data (decided by the maintainer, 2026-12-22):** write **both**. The drawing goes out as OXT's compiled data (image flag bit 22, data starting `LCD`, see `svgdraw-spec/`), so OXT draws it, **and** the plain SVG path or text goes into a custom property on the same object, named `xtSVGData` (the name follows the `xt` prefix of `xtScriptColors` and `xtMenuOpener`; settle it in the first commit and keep it in one constant). Import reads it back: when `xtSVGData` is there it wins over decompiling the compiled data, so a stack saved from libreXTalk, opened in OXT, and opened here again keeps its original SVG. If OXT edits the drawing and the compiled data no longer matches `xtSVGData`, the compiled data wins and the report says the plain copy was out of date. Compare by recompiling `xtSVGData` and checking it against the stored data.
- **Widget scripts and behaviors** are written as for any control. A stand-in whose `kind` has no entry in the table is written as a plain group or dropped, and reported by name.
- The widget's **extension identity** (its `kind` string) is what OXT looks up when it opens the file, so a wrong or missing string means a broken widget in OXT. Test that every `kind` in `parts.xt` either has a table entry or is listed as unsupported.

## 3. The report

Every property, object, or feature that does not map one to one gets one entry. Three outcomes (CLAUDE.md 5.12):
- **lossless**: not listed unless asked.
- **degraded**: written, but changed. The entry names the substitute ("graphic style `polygon` written as `curve`").
- **dropped**: not written. The entry says why.

Suggested shape in `xt-stackfile`:

```rust
pub struct ExportReport { pub entries: Vec<ReportEntry> }
pub struct ReportEntry { pub object: String, pub what: String, pub outcome: Outcome, pub reason: String }
pub enum Outcome { Degraded, Dropped }
pub fn write_stack(stack: &PartNode) -> Result<(Vec<u8>, ExportReport), XtError>
```

`PartNode::notes` is how import reports losses today (OXT-4). The export report is the same idea going the other way; keep wording and style consistent with those notes.

Rules:
- A kind or property the capability table does not know is **dropped and reported**, never skipped without an entry.
- Order and numbering of ids must be stable: writing the same stack twice gives identical bytes.
- Writing then reading must end exactly at the end byte, as the reader already insists.

## 4. Capability table

One table in code (a `const` list or a small data file next to the writer), per kind and per property: how it maps, or `degraded(reason)` or `dropped(reason)`. The importer's table of flags (`oxt-import.md` sections 3 to 3j) is the source. Keep it in one place so a later exporter for another format can reuse its shape.

## 5. Before saving

- **Interactive:** `save stack ... as "name.oxtstack"` (and the File menu path) first shows the report through the `Host`'s `answer` with Save and Cancel, in the same way other warnings are shown. If the report is empty, no dialog.
- **Non-interactive** (`xt export in out.oxtstack`): print the report to standard error, write the file, exit 0; `--strict` makes any degraded or dropped entry an error and writes nothing.
- The report is also available to scripts after a save, in `the result`, as import's notes are after `open stack` (OXT-4).

## 6. Where it plugs in

- `crates/xt-stackfile/src/lib.rs`: add `Format::Oxt` for `.oxtstack` and teach `format_for_path` and `encode`. Check that `.oxtstack` and `.xtstack` do not collide (`a.oxtstack` does not end with `.xtstack`, but add a test).
- `encode` returns bytes only, so add a variant that also returns the report, and let the host show it.
- `crates/xt-cli`: `xt export <in> <out>` choosing the format from the output name; `xt convert` can come later.
- `crates/xt-wasm` and `web/`: the web host already reads `.oxtstack`; saving one is a download of the bytes. Leave this for a second pass unless it is small.
- Docs: update `docs/design/oxt-import.md` step 4, `docs/claude/03-parts-and-formats.md`, the CLAUDE.md status lines, and add a rule id (next free `OXT-` number) per behavior.

## 7. Tests

0. **Widgets:** each widget sample (section 2a, step 2) reads into its stand-in and writes back with the same property array, byte for byte where possible; the differences are listed and explained.
1. **Round trip, tree level:** for every sample in `crates/xt-stackfile/tests/oxt/`: read, write, read again; the two trees are equal except `notes`. Samples that cannot round trip are listed by name in the test with the reason.
2. **Round trip, byte level:** for the plain samples (`button-plain`, `field-plain`, `group-plain`, `graphic-plain`, and so on) the written bytes equal the original bytes, or the differences are listed and explained. This is the strongest check of the layout.
3. **Report tests:** a stack with a feature OpenXTalk lacks gives exactly the expected entries; an empty report for a plain stack.
4. **Format checks:** header, version, and end byte; reading our output with the existing reader never silently drops anything.
5. **Manual check by the maintainer:** open the written files in OpenXTalk Beyond. Where `OXT-Beyond` tools are available in the session, use them to open the file and compare; otherwise list the files to open.

## 8. Rules for this work

- **Clean room (CLEANROOM.md):** the format comes from `The OXT stack file formats.pdf` and from stacks observed in OpenXTalk Beyond, one property changed at a time. Never read LiveCode or other GPL engine source.
- No new dependencies. `cargo test`, `cargo clippy`, and `cargo deny check` stay clean.
- New observations about the format go into `docs/design/oxt-import.md`, with the sample files that show them.
- If the layout of a record cannot be known from the samples, say so in the report and the docs rather than guessing. Ask the maintainer for a new sample made in OpenXTalk Beyond (change one property at a time, like `tools/oxt-samples.livecodescript`).

## Our library names in exported scripts (maintainer, 2026-12-26)

Not built.
Our libraries' names are OpenXTalk's without `rev` (`openDatabase`, `XMLCreateTree`), and OpenXTalk knows only its own, so saving in its format should write those in the scripts.

- Import changes nothing: a script keeps the `rev` names it came with, which are synonyms here.
- Export changes only calls, found by the parser: never text in quotes, comments, or a variable's name.
- A name the stack has its own handler for is left alone, since that handler is what runs.
- The names come from the same tables that register the synonyms, so there is one list.
- The report says which scripts were changed.
