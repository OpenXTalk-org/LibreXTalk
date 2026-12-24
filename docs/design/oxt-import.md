# Importing OpenXTalk and LiveCode stacks (design draft)

Status: **first step built** (2026-11-29, rules OXT-1 to OXT-4). Source: `The OXT stack file formats.pdf` (Seth Morrow, 2026-11-19), docs only (CLEANROOM.md). CLAUDE.md 5.12 sets the goal: import and export the formats OpenXTalk supports, downgrading gracefully and never dropping anything silently.

## 1. Shape

- The reader lives in `xt-stackfile` (`oxt.rs`) and produces the same `PartNode` tree every format uses, so the engine needs nothing format-specific. `decode` recognizes the file by its contents, not its name.
- **The loss report** is `PartNode::notes`: one plain sentence per thing the import couldn't keep. After `open stack`, the engine puts the notes in `the result` (OXT-4). Nothing is dropped silently; if something can't even be noted, the import fails with an error instead.
- Three outcomes for every piece of a foreign stack (5.12): **kept** (mapped exactly), **kept differently** (mapped onto something close, with a note), **not kept** (listed in a note).

## 2. Built (step 1)

| Rule | What |
|---|---|
| OXT-1 | Script-only stacks (`.livecodescript`, `.oxtscript`): UTF-8 or UTF-16 with a byte-order mark, or plain text (UTF-8, else Latin-1); the `script "Name"` line, then the stack script. The stack gets a background and a card, as libreXTalk stacks have. A `with behavior "Other"` is noted: libreXTalk has no behaviors yet. |
| OXT-2 | Binary headers: `REVO` with its version (digits, and letters for future versions), or the MetaCard header; the character set; an old Home stack's extra strings. Refused as the document says: newer than 8100, encrypted stacks, a MetaCard header damaged by a text-mode transfer. A readable header then says which format it is and that object reading isn't built yet. |
| OXT-3 | Typed values (custom properties, format 7000+): every type code, with the real (code 4) little-endian as the document says; maps, sequences, and lists become arrays, data stays binary. |
| OXT-4 | The loss report in `the result` after `open stack`. |

Checked against real files on the maintainer's Mac (headers only, 2026-11-29): two `.rev` stacks report format 5500, an `.oxtstack` is recognized too.

## 3. The gap before objects can be read

The document numbers the flag bits shared by every kind (bits 3 to 13 and 27) and a few per kind (a stack's title 25, decorations 21, resizable 24, menubar 17, stackFiles 31, link colors 5; an image's filename 16, its compression 17, 18, 22, true color 15, and a different display size 23). But the per-kind bits that decide **which fields follow** are named without numbers: a button's `F_HAS_ICONS`, `F_LABEL`, `F_LABEL_WIDTH`, `F_NO_MARGINS`, `F_MENU_STRING`, `F_MENU_LINES`; a group's `F_LABEL`, `F_MARGINS`, `F_BOUNDING_RECT`; a field's `F_TABS`; an image's `F_ANGLE`; a graphic's `F_DASHES`, `F_G_LABEL`; a scrollbar's `F_SAVE_ATTS`, `F_HAS_VALUES`; a clip's `F_LOUDNESS`, `F_FRAME_RATE`, `F_SCALE_FACTOR`. The layout of a field's per-card text record (`OT_FDATA`, before its paragraphs) is also only partly given.

Two clean-room ways to close it:

1. **An addendum from the document's author** listing those bits and the `FDATA` layout. Documentation again, so it fits the rules. Preferred.
2. **Observation** (CLEANROOM rule 1): make small stacks in OpenXTalk Beyond (installed on the maintainer's Mac), one property at a time, and compare the bytes; record product, version, and date for each finding.

## 3a. Observed (2026-11-29)

From 41 sample stacks made by `tools/oxt-samples.livecodescript` in **OpenXTalk Beyond 0.2.8-dp.2 (build 2026.1119.2314)** on macOS, all format 7000, each differing from a plain one by a single property (CLEANROOM rule 1). Kept on the maintainer's Mac in `tools/OXTStackSamples/`; copies of the ones the tests use are in `crates/xt-stackfile/tests/oxt/`.

**Common header, a detail the document leaves open:** after the color flags (`u16`) comes a `u16` count of colors, then that many (Color, color name); then the pattern-count-and-AF word.

| Kind | Bit | Meaning | Data it adds (in tail order) |
|---|---|---|---|
| stack | 25 | title | the title string after the icon id |
| button | 21 | `F_LABEL` | label string, after the icons |
| button | 24 | `F_LABEL_WIDTH` | `u16`, after the label |
| button | 23 | `F_MENU_STRING` | the menu text, after the menu name |
| button | 26 | `F_MENU_LINES` | `u16`, after the menu mode |
| button | 18 | showName | none |
| button | 25 | `F_HAS_ICONS` (told apart from bit 17 by a real stack that sets 25 alone, 2026-11-29) | 5 × `u32` icon ids, first in the tail |
| button | 17 | set with 25 by `set the icon` (probably showIcon) | none |
| button | 22 | `F_NO_MARGINS` (from the same real stack) | the margins are left out |
| button | 0-2 | style: 0 standard (default), 3 checkbox, 5 menu | none |
| group | 21 | `F_LABEL` | label string |
| group | 19 | `F_MARGINS` | 4 × `i16` |
| group | 25 | `F_BOUNDING_RECT` | Rect |
| group | 24 / 30 | set on a plain group; `backgroundBehavior` clears 24 and sets 30 | none |
| field | 18 | lockText | none |
| field | 26 | `F_TABS` | `u16` n + n × `u16`, after firstIndent |
| image | 26 | `F_ANGLE` | `u16`, after xHot and yHot |
| graphic | 20 | `F_DASHES` | `u16` n + n × `i8`, after the style's data |
| graphic | 25 | `F_G_LABEL` | label string |
| graphic | 0-2 | style: 0 rectangle (default), 4 oval (start and arc angle, `u16` each) | |
| scrollbar | 14 | `F_SAVE_ATTS` | thumbPosition, thumbSize, lineIncrement, pageIncrement (`u16` each) |
| scrollbar | 16 | `F_HAS_VALUES` | startValue, endValue (strings), numberFormat (3 × `u16`) |

Also seen: margins of 0 are written as zeros (no flag), so `F_NO_MARGINS` wasn't observed; a button's tail after the margins is menu name, (menu string), `u8` family and menuButton, `u8` menuMode, (menuLines), accelerator text, `u16` key, `u8` modifiers, `u8` mnemonic, then its property sets and `OT_BDATA` records (`u32` card id, `u8` hilite); a field's `OT_FDATA` record is the `u32` card id followed directly by its paragraphs; a plain style run's flags are `0x27000008` (font index present, and inherit font, size, and style), its offset and length in UTF-16 units times two; the player's tail matches the document (empty filename, start and end times `0xFFFFFFFF`, rate `0x0CCCCCCC` for 1.0). The IDE adds a custom property set `cREVGeneral` holding `revUniqueID` to every control.

**Still to observe:** a group with controls inside (real stacks with groups read correctly to the end, which suggests the layout is right); radio buttons and the other styles and menu modes; embedded images; clips.

## 3b. Built: reading binary stacks (OXT-5, OXT-6)

Format 7000 and later: the stack (name, rect, title as `label`, menubar, resizable, font table, script), cards with their `OT_PTR` lists, background groups (a card shows its first; others are noted), buttons (label, style standard/checkbox/menu, menu text, hilite, showName), fields (text from the shared or first per-card record; style runs noted), groups and their children, images (a file name, or GIF/JPEG/PNG bytes kept as the image's data), graphics (rectangle, oval, line size, label), scrollbars (values and thumb), players, widgets (a plain part, noted), colors and color names, custom properties (the unnamed set as properties; each named set as one array property), and scripts. Reading must end exactly at the end byte, or nothing is opened: a misread never drops the rest silently. Scripts that don't compile in libreXTalk are kept as text and listed (OXT-6), so a stack opens and its notes double as a compatibility list. Older formats (below 7000), clips, substacks, EPS, and palettes are refused or noted.

Tried on three real stacks of the maintainer's (formats 7000 and 8100, up to 460 KB): all read to the end and open, with notes such as a tree-view widget, field scrollbars, substacks, and scripts using syntax libreXTalk lacks (`answer file ... with type "JSON Files|json|JSON"`, among others).

## 3c. Observed in real format-7000 stacks (2026-11-29)

About 70 `.rev` files of format 7000 from the maintainer's collection (from the internet; only their structure was used):

- **Data after the end byte:** many carry a 4,208-byte web page after the end byte (an artifact of the site they came from). OpenXTalk stops at the end byte; so does libreXTalk, noting how many bytes it ignored.
- **Menu modes on disk:** 0 is pulldown and 8 is tabbed; a tabbed menu with items stores a `u16` menuHistory after its mode. Modes 1, 6, 7, and 10 also occur; `tools/oxt-samples-2.livecodescript` will map them.
- **Scrollbars after a field:** an ordinary scrollbar control may follow a field. A field's or group's own scrollbars are the scrollbars no card points at; they are noted, not kept.
- **Graphic styles** 1, 2, 5, and 6 occur, to be mapped by the second sample set.

With these, 46 of the 70 open; the rest wait on menu modes and graphic styles, and five on a misread not yet traced.

## 3d. Older formats (OXT-8, 2026-11-29)

Formats 2700 and 5500, from the document's descriptions: legacy strings (a `u16` length counting the NUL, then 8-bit text in the header's charset, MacRoman or Latin-1), the unnamed custom property set inline after the rect (a legacy array), named sets as legacy arrays, scripts at the start of the extended block (NUL-terminated) or in the long-script field, 5500's UTF-8 stack titles and tooltips, paragraph text as raw bytes whose runs are UTF-16 by bit 29, and UTF-16 labels for fonts tagged unicode. Checked on the maintainer's `.rev` files (formats 2700 and 5500, from the internet; structure only) and by a hand-built test stack. Across every REVO file there: 158 open, about 70 wait on graphic styles and menu modes, 8 are encrypted (refused, as OpenXTalk Community does), and about 25 still misread.

## 3e. More from real stacks (2026-11-29)

- A style run's old color-name strings (bits 18 and 20) sit right after their colors: text color, its name, background color, its name.
- An extended block's type section begins with data before its tag for some kinds, as the document's table says: a button's `u32` hover icon id, an image's `u8` resize quality. A block that still can't be read is skipped (its length is known) with a note, never failing the stack.
- `XT_OXT_TRACE=1` prints each record as it is read, for working out stacks that don't open.
- **Pictures** (observed in a data grid): with no compression bits and bit 15 (true color), the data is the engine's run-length pixels (a `u32` size, the runs, then the mask size and mask, then with bit 23 the pixel width and height). They are kept, written as a PNG (stored deflate, no dependency); a mask is noted as not kept. Palette pictures and PICT or metafile pictures are skipped by their sizes and noted, instead of failing the stack.
  A compiled drawing (bit 22, data starting "LCD") is kept as the image's text and shown as SVG (DRW-7, 2026-12-05, from `svgdraw-spec/`). An empty image writes no data at all.

- **Style runs** (OXT-11, 2026-12-02), from the document's block record: a run's font table index gives its font, size, and style, each only when its inherit bit (24, 25, 26) is clear; then its colors, `textShift`, and `linkText`. Offsets count UTF-16 units times two from 7000, stored bytes below. A styled field becomes `htmltext`. Checked on 1,859 of the maintainer's stacks (3,060 styled fields): every field's plain text is the same as before.

## 3f. MetaCard stacks (2026-11-29)

47 MetaCard files on the maintainer's Mac (from the internet; structure only). The header's legacy string ("once the stackFiles list") holds the stack files list in MetaCard 2.0 files, so it is read by its length. MetaCard 2.3 and 2.4 stacks read like 2700 ones (13 open; others wait on graphic styles and menu modes). **Versions 1.4 to 2.1** (OXT-14, 2026-12-04) differ in four places, worked out from the bytes of nine of the maintainer's stacks, which now all read to their last byte: the first of the two strings before the stack's icon id holds text (such as `LTRLYTBT`); stack flag 5 is set but no link colors follow; a button always has its icon's id, and with flag 25 the highlighted icon's, where newer files have five; and an option menu (mode 8) keeps its `menuHistory` whatever its style and menu text. No 2.2 stack was seen: it is read as 2.3.

MetaCard 2.4 (the MC IDE 4.1 help stack, `mchelp.mc`, 2026-12-09): a style run may set bit 18 with no color (bit 14) and then has no color-name string; before format 2700 a color name is read only with its color (bits 18 and 20 with 14 and 17; OXT-11). With that the stack opens whole, and every script in the four MC IDE 4.1 stacks compiles.

## 3g. The second sample set (2026-11-29)

28 more samples from `tools/oxt-samples-2.livecodescript` (OpenXTalk Beyond 0.2.8-dp.2, format 7000):

- **Button styles**, flag bits 0-2: 1 roundRect, 3 checkbox, 4 radioButton, 5 menu, 7 rectangle; 0 is standard (border and opaque, bits 5 and 6), opaque (6 only), shadow (7), or transparent (neither 5 nor 6).
- **Menu modes**, the byte after the menu text: 1 tabbed, 6 pulldown, 7 popup, 8 option, 9 cascade, 10 comboBox (0 for buttons that aren't menus). Option and tabbed menus with items store a `u16` menuHistory after it. (3c's "8 is tabbed" was a misreading: that stack's button was an option menu.)
- **A menu made as a stack** (FN-6, 2026-12-17): `menuName` names a stack whose card opens as the menu ("MC Stack Menu" in `mctools.mc`), as palettes of brushes, line sizes, and colors do. It is the button's `menuName`, which opens it (MNU-28). Such an option or tabbed menu, with no items of its own, also stores its `u16` menuHistory. The same in every such button seen, formats 2400 to 8100.
- **Graphic styles**, bits 0-2: 0 rectangle, 1 roundRect (`u16` radius), 2 polygon (`u16` marker line size, markers, then `u16` arrow size and points), 3 curve and 6 line (`u16` arrow size, then points), 4 oval (start and arc angles), 5 regular (`u16` sides). Points are `u16` count and `i16` x, y pairs; they are kept as the graphic's `points`.
- **Field scrollbars:** bit 23 is a field's vertical scrollbar and bit 22 its horizontal one; the field's own scrollbar records follow it, and no card points at them.
- A group with controls inside, an embedded PNG, and a second card read as expected.

With these, 289 of the 343 stack files on the maintainer's Mac open; most of the rest open and then stop on a command or function their startup scripts use that libreXTalk lacks.

## 3h. The look flags (2026-12-10), OXT-15

22 samples made in **OXT-Beyond 9.7.1-BeyondEngine** on macOS, format 7000, each a plain button, field, or graphic with one property changed (kept in `crates/xt-stackfile/tests/oxt/` under the names OXT-Beyond saved them with):

- **Bits 5, 6, and 8** of a button's or field's flags are `showBorder`, `opaque`, and `threeD`; all three are set by default.
- **Bits 9-10** are `textAlign`: 0 left, 1 center, 2 right; a new button is centered, a new field left.
- **Bit 15** of a button is `autoHilite` (set by default).
- **A graphic's bit 6** is `filled`; setting its `opaque` sets the same bit. A graphic's `showBorder` changes no byte.
- **Margins** are four `u16` in the order left, right, top, bottom (a button with margins 1, 2, 3, 5 by left, top, right, bottom stores 1, 3, 2, 5); a button's default is 4, a field's 8, as OXT-Beyond's dictionary says.
- A byte near the end of the header also changes with the border, opaque, and threeD; it isn't needed to read them.

## 3i. Objects on the clipboard (observed in OXT-Beyond, 2026-12-16)

Copied objects are one system type: `com.runrev.livecode.objects-1` in `the rawClipboardData` on macOS, also seen there as the class `RSTK`.
OXT's Dictionary says the data of `the clipboardData["objects"]` can be saved and read back by another copy.
Observed with a copied button, then with a button and a field:

- Each object is a block, and several follow one another with nothing around them: `REVO2700` (that number even in a current engine), a big-endian u32 with the length of the rest, and the rest.
- The rest holds the object three times, for formats 2700, 5500, and 7000: each time a character set byte (1), a font table (a u16 count, then as in a stack file), the object's records as in a stack file of that format, and a zero byte.
- Ids are 0. A group's controls are inside it; a card's follow it, in its order (the ids the card lists don't match anything).

**Built (CPY-9, 2026-12-16):** `oxt::read_objects` reads these on the Mac, the last of the three; `paste` then works as with objects copied here. The samples are in `crates/xt-stackfile/tests/clipboard/`.
Not built: the type's name on Windows and Linux; a card's shared groups stay plain groups.
In OXT `copy` puts objects on the system's clipboard even between `lock` and `unlock`.

## 3j. Copying to OXT, and more flags (observed in OXT-Beyond, 2026-12-16)

**What OXT accepts:** a block with only the oldest form pastes; one with only the newest after `REVO2700` doesn't; one with only the newest after `REVO7000` or `REVO8100` does.
OXT writes such a block itself, `REVO8100` and the object once, for a widget, whose record older engines don't have.
A run's offset and length are then u32, as in a format 8100 stack.

**More flags**, from 75 objects copied with one property changed each:

| Kind | Bits |
|---|---|
| field | 0 vGrid (with 16), 1 hGrid, 7 shadow, 14 autoTab, 15 dontSearch, 16 dontWrap, 17 fixedLineHeight, 19 showLines, 20 sharedText, 21 listBehavior (with 16 and 18), 24 multipleHilites, 25 nonContiguousHilites, 28 autoHilite is false, 29 toggleHilites |
| button | 13 traversalOn, 14 autoArm, 16 sharedHilite, 29 armBorder, 31 hiliteBorder; the family is the high half of the byte before the menu mode |
| graphic | 21 startArrow, 22 endArrow, 24 antialiased |
| scrollbar | 15 scale, 18 progress |
| group | 5 showBorder, 6 opaque, 18 showName, 22 and 23 its scrollbars |
| image | 17 GIF, 18 JPEG, both PNG |
| every control | 27 lockLocation; in the word after the colors, bit 6 is showFocusBorder false, 9 cantSelect, 12 a toolTip, 10 an ink (one byte, its number in `xt_core::inks::INKS`, after the toolTip), 5 a blendLevel (one byte, 100 less the level, after the extended block; saved stacks, 2026-12-20) |

**A font of its own:** bit 3, and the extended block ends with a byte saying which parts are the object's: 1 the font, 2 the style, 4 the size.
The font table's entry for text with no font is `(Text)`.
**The SVG icon widget** saves an array: `hilited`, `flip vertically`, `maintain aspect ratio`, `angle`, `svg path`, `fillRule`, `iconPresetName`.

**Built (CPY-11, OXT-16):** `oxt_write::write_objects` writes the newest form alone; `read_objects` reads it; the field flags are kept when stacks and objects are imported.
Pasted in OXT-Beyond by test: buttons, fields, graphics, an icon, a scrollbar, a group, and a card with a shared group.
Not written: the browser widget, clips, accelerator keys.

## 4. Next steps

1. With the bits known: read the stack, cards (`OT_PTR` lists), groups and backgrounds, buttons, fields (plain text first, style runs noted as not kept), scrollbars, images (embedded PNG, GIF, and JPEG kept as they are), graphics, players, audio and video clips, custom property sets, and the font table. Each with notes for what isn't kept: EPS, magnify and color palettes, widgets without a libreXTalk kind, behaviors, styled text, substacks (until libreXTalk has them).
2. Map OXT's model onto ours: a card may show several shared groups in OXT and one background here, so the first shared group becomes the background and the rest are noted (or the model grows; CLAUDE.md 5.17).
3. Clips (OXT-17, built 2026-12-17): an audio or video clip record is the common header, then a u32 size and the bytes; an audio clip then has u16 format, channels, sample width, and rate (from the format document). Format 1 with 1-byte samples is mu-law (observed: MetaCard IDE 4.1's "glissant.au" rests at 0xFF, mu-law's silence), turned into a 16-bit WAV file; other formats are taken as linear PCM with a note, until a sample is observed. The loudness flag bit and a video clip's frame rate and scale bits are still to observe. Reading no longer stops at clips, so the stacks after them (MetaCard's mcPluginsManager) are read.
4. Export (5.12): **built** (OXT-20, 2026-12-24) as writing REVO8100 (`write_stack`, which can write 7000 too, for the byte comparison with OXT-Beyond's samples), with a warning for each thing left out (see 03, 5.12, OXT-20, and WID-4 for stand-ins). Still to do: clips, accelerator keys, the browser widget's state.

## Observed in real stacks (2026-12-03), OXT-12

From the maintainer's collection of `.rev` files (formats MetaCard 2.4 to 8100):

- **Decorations bit 5 (`0x20`)** means a custom window shape: the `u32` image id follows.
- **Palette pictures:** up to 8 colors, one run-length plane per color, one bit a pixel. More colors: one run of palette numbers, 4 bits a pixel up to 16 colors, else 8. Rows are padded to 4 bytes, and the first pixel is in the high bits. The mask has the same form, with a bit set where the picture shows. They are kept as PNG pictures.
- **A password-protected substack** (record 22) is left out with any after it; the mainstack still opens.
- **Ids used twice in one stack** happen; the later object gets a new id, with a note.
- A **color palette** object (record 17) becomes a plain part.
