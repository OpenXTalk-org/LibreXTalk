# Importing Mac HyperCard stacks (MHC)

Status: step 1 built (2026-12-05), in the `xt-mhc-stak` crate, and kept part ids (OBJ-43).
Rules MHC-1 to MHC-13, SFM-8, and OBJ-43.

## Where it comes from

- The reader is a port of `HC/hc_origine.c` from HC, by Patricia Benedetto and Claude (github.com/cleobuline/hc, commit 2410cab, read 2026-12-05).
  HC is MIT; its notice, with both authors' names as it asks, is in `crates/xt-mhc-stak/LICENSE-HC`.
- HC took the format from two independent descriptions: Pierre Lorenzi's HyperCardPreview `StackFormat.md` (MIT) and Andrew Plotkin's `stakread.py` (no license, so facts only).
  HC checked its reader against the second, and its test writer has to satisfy the format's own checksums.
- Not taken from HC: `HCicons.m` (Apple's icons, excluded by its license), its `sounds` folder (HyperCard-style names; our rule 3), and `hc_icons.c` (not checked yet).
- The test writer in `src/tests.rs` is a port of the writer in HC's `tests/harnais/origine.c`.

## The name (maintainer, 2026-12-05)

`xt-mhc-stak`: `mhc` for Mac HyperCard, so Apple IIGS HyperCard (a different format) can come later beside it; `stak` for the Mac file type.
"HyperCard" is Apple's trademark and stays out of crate names (CLAUDE.md 4, rule 6).

## Rules

- **MHC-1** `xt_stackfile::decode` gives a file whose bytes 4 to 8 are `STAK` to `xt_mhc_stak::read`, which returns the same `PartNode` tree as the other imports, with `imported` set and notes for what it couldn't keep (OXT-4, OXT-6).
  Only the data fork is read; the resource fork (icons, sounds, color) comes in a later step.
- **MHC-2** The file is a chain of blocks; each block's size must lead to the next, and the chain must end exactly at the end of the file.
  A size whose top byte is damaged (HC measured 0x40000400 on a real MAST block) is repaired with its low three bytes only when the chain then ends exactly at the end of the file, and noted.
  A damaged file is refused whole, never half read; every shortened copy and every spoiled byte of a test stack gives an error or a stack, never a crash.
- **MHC-3** Text is MacRoman, turned into UTF-8; a return, or a return and line feed, becomes one line break.
  0xDB is the euro sign, as Python's codec and HC give it (it was `¤` before Mac OS 8.5).
- **MHC-4** The STAK block gives the card size (height first; zero means 512 by 342) and the stack script (at 0x600).
  Its checksum (the 32-bit numbers up to 0x600 add up to zero) is checked; a wrong one is noted, not refused.
  A stack with private access (encrypted) is refused.
- **MHC-21** (2026-12-24) HyperCard 1.x stacks (format 1 to 8) open, from HyperCardPreview's `StackFormat.md` ("Stacks of HyperCard 1.xx", MIT): their block headers lack the unused four bytes at 0xC, so card, background, and bitmap blocks get them back as the file is read and the 2.x reader sees its own layout; the stack block keeps its places; in the card list the numbers sit four bytes earlier but the page references stay at 0x30, and in a page the checksum sits at 0x10 and the card references stay at 0x18; a part's text is its id and plain text up to a zero, unaligned (1.x has no styled text, fonts, or style table).
  Some 1.x stacks leave the card list's checksums and second count at zero (values 1.x didn't write are zero); then only those checks are skipped.
  Measured on "HC Stuff": all 7 1.x stacks open (1,2,4,10,20,26,63 cards, 70 pictures, no damage notes), and with them all 78 stacks in the folder (298 pictures).
- **MHC-22** (2026-12-24, maintainer: "Can we at least support AddColor perhaps through translation to our modern formats?") AddColor's colors (HyperCard 2.x Color Tools) come in from the stack's `HCcd` and `HCbg` resources, read from "AddColor resource format" on hypercard.org (written up by Mister Z; docs only): records of a button or field (id, bevel, color), a rectangle (rect, bevel, color), or a picture (rect, transparency, a PICT's name); the top bit of a record's first byte hides it.
  AddColor painted them over the black-and-white card, darkening only, so each becomes a part drawn with the `blendMultiply` ink: a button's or field's color is a rectangle just beneath it (and an opaque one's backColor), so it never catches the part's clicks; a rectangle or picture goes above its layer's painting and beneath its parts; an opaque picture is drawn as it is, since it covered the colors beneath it.
  A bevel is borderWidth edges in a lighter and darker shade of the color.
  A bevel's depth is its low byte; HyperGASP Tour 2.4 puts other numbers in the high byte (a texture perhaps, unproven), and such a color is drawn with its bevel only (drawn plainly, its full-card black hid everything), with a note.
  Notes also name colors for cards the stack no longer has, colors whose part is gone, pictures that are files beside the stack, and card colors that lie over background parts and may catch their clicks.
  Measured: HyperGASP Tour 2.4 gets 120 color parts on its cards; checked by eye on its Colorize Palette card.
- **MHC-23** (2026-12-24, maintainer) A HyperCard stack opens with `stackAppearance` light: HyperCard had no dark mode.
- **MHC-24** (2026-12-24, maintainer) Externals that came with HyperCard get stand-ins in the standard library (`stdlib/externals.xt`), since libreXTalk never runs an external; a stack's own handler of the same name comes first. `addColor` does nothing, as its colors are imported (MHC-22); its visual effects aren't played.
- **MHC-25** (2026-12-24, maintainer: remove those constants for HyperCard stacks) The constants HyperCard didn't have (`cr`, `lf`, `crlf`, `eof`, `null`, `backslash`, `slash`) give way to a variable of the same name, as `sr` does (TBL-12): HyperCard's own were colon, comma, down, empty, false, formFeed, lineFeed, pi, quote, return, space, tab, true, up (HyperTalk Reference 2.4). It holds in every stack, not only those with HCAddressing: OpenXTalk refuses to set these names, so no script that runs there sets one, and scripts compile before their stack is known. HyperGASP Tour 2.4 uses `CR` as a variable.
- **MHC-26** (2026-12-24, maintainer: "start step 1 of the IIGS importer") HyperCard IIGS stacks open: their cards, backgrounds, buttons, fields, texts, and scripts.
  The format is the Mac's 2.x blocks with every number little-endian, as the IIGS keeps them, told apart by format 5 at 0x10 read little-endian (a Mac stack's 1 to 10 read that way are 0x01000000 and up).
  Its layouts come from Hutchboy's HyperCardGS Stack Scope (MIT, read for design; see CLEANROOM.md), checked on Apple's HyperTalk Help stack for HyperCard IIGS (observed 2026-12-24; Apple's, never in the repository).
  Cards and backgrounds have 12-byte headers, as in HyperCard 1.x; the counts and sizes of the part list and the texts sit at 0x24 to 0x31, so both lists are checked against their sizes; a layer with flag 0x0400 holds a color set of 16 colors before its name (read since MHC-28, for its picture).
  A part's record is 0x2A bytes before its name, in its own layout: kind and flags at 4 (1 a button, 2 a field; 0x8000 hidden, 0x4000 shared, a button's family in bits 4 to 7), the style at 0xE (buttons: transparent, opaque, rectangle, roundRect, shadow, checkBox, radioButton; fields: 0 transparent, 1 opaque, 2 rectangle, 4 shadow, 7 scrolling), and the text settings from 0x18; the font's IIGS family isn't mapped yet.
  A script is the number 4 and then its text; a card's text record of the one byte 0x81 or 0x80 is a button's hilite on that card, on or off, not text.
  The card list's numbers have their own places (pages at 0xC, cards at 0x14, a reference's size at 0x18, the pages from 0x28), and its checksums aren't known, so its card counts are checked instead; a reference's flags are the Mac's in mirror order (all 314 cards of the Help stack: 0x01 named, 0x02 first of its background), so marked is read as 0x08, unproven since that stack has no marked card.
  A stack with no card size is 640 by 200, the IIGS screen; pictures (step 2, MHC-28), colors (step 3), and the resource fork in the IIGS's own resource format (step 4: icons, sounds, fonts) aren't imported yet, each with a note.
  Measured: the Help stack opens with its 314 cards and 3 backgrounds in the list's order, and (before MHC-28) only the pictures' note; its scripts need `push card` and `pop card`.
- **MHC-28** (2026-12-24, step 2 of the IIGS importer) A HyperCard IIGS card's or background's picture becomes its picture image, as a Mac one does (MHC-14), in the IIGS's 640 mode and in its colors.
  Its BMAP block is the Mac's layout little-endian: the format word 4 at 0x10 and the byte 2 at 0x13 (the one form seen), the card's, mask's, and image's rects at 0x14, 0x1C, and 0x24, the packed sizes of mask and image at 0x34 and 0x38, the data from 0x3C.
  Pixels are two bits each, four to a byte, in rows that start at the 8-pixel column at or left of the layer's rect.
  The rows are packed in a IIGS form of the Mac's scheme, not the Toolbox's PackBytes (which IIGS picture files use): a command for each row (0 its bytes, 1 a word across it, 2 to 5 packed and then combined by exclusive or with the row before or the one before that, 16 and 17 a copy of either, 18 to 20 set the mode, 33 to 79 repeat the next command, reading its data again each time), and within a packed row runs of zero, literal, one repeated, or four repeated bytes; the row before the first is all ones.
  A mask with a rect and no data covers all of it; where the mask is clear the pixel is transparent; a mask partly set (values 1 and 2, which the IIGS combines bit by bit) is shown as opaque, with a note.
  Colors: in 640 mode the column picks a quarter of the 16-color palette (columns 0 to 3 of each four use colors 8, 12, 0, and 4 on), as Apple's *Apple IIGS Hardware Reference* describes; the palette is the layer's own color set, else its background's, else the stack's (at 0x60 when bit 0x0400 of the word at 0x4C is set), else QuickDraw II's standard 640-mode one (black, red, green, white; black, blue, yellow, white; twice). Each color is four bits of red, green, and blue.
  The layout and commands are from Hutchboy's HyperCardGS Stack Scope (MIT, read for design), written anew in Rust (`iigs_paint.rs`).
  Measured: all 8 pictures of the HyperTalk Help stack read to their last byte (`XT_IIGS_STACK=<file> XT_IIGS_PNG=<folder>` writes them out to look at).
  Not yet: 320 mode and fill mode (no IIGS stack seen uses them for card paint), and pictures drawn at the IIGS's tall pixel shape (they are shown at 640 by 200).
- **MHC-27** (2026-12-24) The real-stacks check (`XT_MHC_STACKS=<folder> cargo test -p xt-mhc-stak real_stacks -- --nocapture`) also compiles every script and tallies the first errors; `XT_SHOW_LINES=1` shows each line.
  Measured on HC Stuff: 1,835 of the 1,891 scripts in its 78 stacks compile (97%).
  The forms that stop most of the rest: a variable named `line` (`go cd LINE`, 15 scripts, read since HCW-1: 41 of 1,891 now fail), `unlock screen with <variable>` (built: VFX-13), an unquoted font name (`set the textFont to New York`, which stays an error: maintainer, 2026-12-24), `answer program` (planned as a picker of programs, maintainer 2026-12-24), `show all cards` (built: SHC-1), `the long version` (built: VER-5, VER-6), and text between handlers. A handler that still doesn't compile is commented out with its error, so the rest of its script runs (OXT-19) that isn't a comment (which HyperCard allowed; OXT-18 opens those scripts with their handlers).
  On the HyperTalk Help stack for HyperCard IIGS: 61 of its 64 scripts compile; the other 3 have text between handlers.
- **MHC-5** The card order comes from the LIST and PAGE blocks, whose checksums (a 3-bit rotation right between terms) and repeated counts are checked.
  If they don't check out, the cards keep the file's order, with a note.
  A card's marked flag is bit 4 of its list entry.
- **MHC-6** Parts: four flags are inverted (a set bit means not visible, not enabled, not fixed line height, not shared highlight).
  Bit 0 is "not enabled" for a button but "lock text" for a field, and the four high bits at 0x0E mean `showName`, `hilite`, `autoHilite`, `sharedHilite` for a button but `autoSelect`, `showLines`, `wideMargins`, `multipleLines` for a field; only the part's own kind's are kept.
  A part's font id can be negative, meaning font -id - 1; names come from the FTBL block.
- **MHC-7** In HyperCard a part's id is unique only on its card or background; libreXTalk's ids are unique in the stack.
- **MHC-8** A part's text is plain or styled; styled text has runs (where each starts, and an entry of the STBL block).
  Runs are kept as character positions; one that starts past the end of its text is dropped without a note (real stacks have them where text was made shorter), one that starts inside a return and line feed is noted.
- **MHC-9** In a card, a text whose part id is positive belongs to a field of the card's background, and is this card's own text for it.
- **MHC-10** The tree: backgrounds (kind `background`), then cards in the stack's order, each naming its background; parts in their layer order; `hcAddressing` on, so `field 1` is a background field and `button 1` a card button, as in HyperCard (OBJ-30); the stack's rect is `0,0,width,height`.
- **MHC-11** Buttons and fields get fresh ids, numbered after the highest card or background id; cards and backgrounds keep theirs.
  Each keeps its HyperCard id as `hcID`, which scripts see and use with `hcAddressing` (OBJ-43): `card button id 7` finds its button.
- **MHC-12** Properties use HyperTalk's names and only what differs from a new HyperCard part is written: `style`, `rect`, `visible`, `enabled`, `showName`, `hilite`, `autoHilite`, `sharedHilite` (background buttons), `family`, `icon`, `titleWidth`, `textAlign`, `textFont`, `textSize`, `textStyle`, and for fields `lockText`, `dontWrap`, `dontSearch`, `sharedText`, `autoTab`, `showLines`, `wideMargins`, `autoSelect`, `multipleLines`, `fixedLineHeight` with `textHeight`.
  Cards and backgrounds: `name`, `marked`, `dontSearch`, `cantDelete`, `showPict`.
  Properties the engine doesn't know yet are kept as custom properties, so nothing is lost.
- **MHC-13** The stack opens in the engine and its scripts run: `openStack` and `openCard` are sent, `field 1` finds a background field, and accented text survives.
  Scripts that don't compile are kept as text and noted (OXT-6).
- **SFM-8** (engine) A stack whose file holds no name takes the file's name, without a `.stak` ending; HyperCard stacks keep their name only as the file name.

## Measured on real stacks (2026-12-05)

The maintainer's copies of Apple's *HyperCard 10th Anniversary* (92 cards, 25 backgrounds), *HyperCard Basics 1* (45 cards) and *HyperCard Basics 2* (103 cards), all format 10.
They stay outside the repository; `XT_MHC_STACKS=folder cargo test -p xt-mhc-stak real_stacks` opens every stack in a folder.

- All three open, and our reading matched HC's own reader line for line (layers, parts, names, rects, styles, visibility, script and text lengths: 2,446 lines), compared with a small C program around `hc_origine.c` in the session's scratch space.
- Style runs past the end of their text, in the 10th Anniversary stack (MHC-8).
- The scripts that don't compile yet (about 20 in the 10th Anniversary stack, 4 in each Basics stack) wait on HyperTalk forms the engine lacks: `there is a menu`, `create menu`, `get menu`, `doMenu` with unquoted items, `click at x,y`, `send openCard` without `to`, `sort cards in bkgnd ...`, `speak ... with voice`, `the clipboard`, `find string international`, `else repeat` on one line, words after a handler's name.
- *HCtoWWW 2.00.03* (a HyperCard-to-web exporter, the maintainer's copy, 2026-12-05): 1 card of 512 by 688, 70 background buttons, 80 background fields, a 22 KB stack script; it opens, agreeing with HC's reader.
  Its 8 scripts that don't compile yet wait on `hide scroll window` (HyperCard's palette windows; since WIN-18 it compiles and only warns, as no scroll palette will be built), `then` on the line after `if` (even after a comment line), `the first marked card`, `go stack ... in a new window`, and `there is a menu`.

- *The maintainer's "HC Stuff" folder* (2026-12-05): 85 stacks, 81 of them inside StuffIt and BinHex archives (unpacked with `unar` outside the repository).
  76 open, 1,198 cards, every one agreeing with HC's reader with no anomalies; the other 9 are HyperCard 1.x.
  In 36 every script compiles; in the rest, 87 scripts wait on HyperTalk forms, most often `the clipboard`, `drag from ... to ...`, menus (`there is a menu`, `put menu "Font"`, `doMenu Copy Button`), `go stack ... in a new window`, `then` on the next line, visual effects named by a variable, `mark card it + 1`, `answer program`, and `CR` used as a variable.

## Decided

- **Part ids** (maintainer, 2026-12-05): keep HyperCard's ids (OBJ-43, in `docs/claude/07-object-model.md`).
- **Card and background pictures** (maintainer, 2026-12-05): each becomes an image, layered as HyperCard did: a background's picture at the bottom of its background, shared by its cards, under the background's parts; a card's picture on the card above the background and under the card's parts.
  Scripts must find them as HyperCard does: they don't count as parts when numbering, and `show card picture`, `hide background picture`, and `showPict` show and hide them.
  Built 2026-12-23 (step 3, MHC-14, MHC-15).

## Steps

1. Built: blocks, header, card order, layers, parts, text, fonts, scripts (MHC-1 to MHC-13).
2. Styled text from the runs and the STBL table.
3. Built (2026-12-23): card and background pictures, WOBA bitmaps to PNG images, layered as decided above.
   MHC-14: each BMAP block a card or background names is decoded (`crates/xt-mhc-stak/src/woba.rs`, written from HyperCardPreview's `StackFormat.md`, MIT) to pixels the size of the card: black where the image's bit is set, white where only the mask's is, transparent elsewhere; then a PNG at the smallest depth (2 bits a pixel for three colors).
   A picture that can't be decoded (data ending early, an unknown code, an impossible size) is left out with a note naming the card or background; one named but missing is noted too.
   MHC-15: the picture is an image marked `hcPicture`, first among its background's or card's children (a card's background comes before its own children), with `resizeQuality` `normal` so it stays sharp drawn bigger.
   The engine doesn't count or number it among the parts (`World::controls` passes it by), never hits it with the mouse (`part_at`; the page gives it `pointer-events: none`), and a card's or background's `showPict` sets its `visible`; `show card picture`, `hide background picture`, and `show picture of card 3` set `showPict`.
   Measured on "HC Stuff" (2026-12-23, through unar for the StuffIt 5 archives): 55 stacks open, 215 pictures, none refused; the note "Card and background pictures aren't imported yet" was on 54 stacks and is gone.
4. MacBinary and the resource fork: `ICON` resources as images with their numbers, so `icon 9831` finds its picture.
   Built (2026-12-23, MHC-16): `xt_mhc_stak::read_with_resources` takes the resource fork's resources (`crates/xt-mhc-stak/src/resources.rs`).
   `ICON` (32 by 32; black drawn, white clear where it reaches the edge and white inside, as HyperCard draws icons, per HyperCardPreview's `Icon Mask.swift`), `ICN#` (with its mask: white where only the mask is set), and `cicn` (indexed color, 1 to 8 bits, with its mask) become images in a substack named "Icons", one card, eight to a row, each with its resource's number as its id and its name ("ICON 128" when it has none).
   A `cicn` comes first, then `ICON`, then `ICN#` (MHC-33, 2027-01-01; `ICON` was first before): one whose number is taken, or 0, gets a new one, noted. Numbers below 0 are kept (MHC-32), the Finder's `ICN# -16455` too.
   A substack has ids of its own, so icon numbers never meet card ids; the main stack's fresh ids (parts, pictures) start above every resource number, so the icon lookup (ICN-1: the button's stack, then the other stacks, substacks too) never finds a picture first.
   The lookup chain: the stack's own icons, then the other open stacks, then libreXTalk's pack (301 to 608, 801 to 999). HyperCard went on to the Home stack, HyperCard, and the System file, which are Apple's (CLAUDE.md 4, rule 3): the notes list the icon numbers buttons use that the stack doesn't hold.
   MHC-17: every resource that isn't imported is counted by type in the notes, and each one that can't be read is named with its type, number, and reason; `XCMD` and `XFCN` resources (and lowercase `xcmd`, `xfcn`) are listed by name, as externals libreXTalk doesn't run.
   MHC-18 (built 2026-12-23): `snd ` resources, format 1 and 2, become the stack's audioClips, named as the resources are ("snd 128" when unnamed), with fresh ids (HyperCard finds sounds by name), as WAV files (`crates/xt-mhc-stak/src/sound.rs`, from *Inside Macintosh: Sound*): the first `bufferCmd` or `soundCmd` gives the header; standard headers (8-bit mono), extended ones (8-bit unsigned or 16-bit big-endian, any channels), and compressed ones as `ulaw`, `raw `, `twos`, or `sowt` are read; the 16.16 rate is rounded to whole samples a second (22,254.54 becomes 22,255).
   MACE 3:1 and 6:1, IMA, and other codecs are noted with the resource's number, never guessed; ffmpeg isn't bundled.
   Measured on "HC Stuff": 23 sounds kept, 1 MACE 3:1 sound noted.
   Measured on "HC Stuff" (2026-12-23): 207 icons in 36 Icons substacks, none refused; 5 stacks have icons renumbered (4 Finder `ICN#` below 1, 1 `cicn` sharing an ICON's number); 42 stacks use icons they don't hold (HyperCard's own); the note "Button icons aren't imported yet", on 49 stacks before, is gone.
   MHC-19 (built 2026-12-23): `PICT` resources become images in a substack named "Pictures", a card each named as the picture, the image's id the resource's number (renumbered, noted, when below 1 or shared).
   The reader is `crates/xt-image/src/pict.rs` (`xt_image::decode_pict`), from *Inside Macintosh: Imaging With QuickDraw* (appendix A, the opcode table) and *Inside Macintosh: QuickTime*: version 1 and 2 pictures; bitmaps and pixel maps at 1, 2, 4, 8, 16, and 32 bits, PackBits and the other pack types, with mask regions; QuickTime JPEG (other codecs noted); lines, rectangles, rounded rectangles, ovals, arcs, polygons, and regions in the five verbs, with pen size, patterns, and colors.
   Not drawn, and noted per picture: text (it needs the Mac's fonts; one note quotes the first pieces), color patterns (drawn in their black-and-white form), uncompressed QuickTime; transfer modes other than copy, or and transparent are drawn as copy.
   Measured on "HC Stuff": 84 pictures kept in 18 stacks, none refused; one registration-form picture has its 22 labels noted as text not drawn.
   MHC-20 (2026-12-23): checked against the documentation. Apple's *HyperCard Script Language Guide* (1993, "Palette", "palette properties") and Goodman's *Complete HyperCard 2.0 Handbook* (palette command) agree: a palette is a `PLTE` and a `PICT` with the same name and number, found along the message path; `palette "Navigator", "100,100"` shows it at a point in card-window coordinates; `close window "Navigator"` closes it; its window has `buttonCount`, `commands` (each button's message, one a line), `hilitedButton` (-1 for action palettes such as the Navigator), and `properties`.
   Neither describes the `PLTE` bytes (where each button's rectangle and message are), and none of the 55 "HC Stuff" stacks holds a `PLTE`, so the substack isn't built yet: each `PLTE` is named in the notes with its picture (kept by MHC-19 in the Pictures substack).
   **Question for the maintainer:** a stack with a palette (any but Apple's Navigator, which is in HyperCard itself) to read the layout from, or a published description of it.
   `PLTE` resources (HyperCard 2's custom palettes, as remembered: a `PICT` picture and rectangles that each send a message; check against documentation) become substacks of the imported stack in palette mode: the picture as an image, a transparent button over each rectangle sending its message, and the palette's name, so `palette "Navigator"` opens it (maintainer, 2026-12-05).
5. The HyperTalk forms listed above (begun 2026-12-05: CTL-19 to CTL-21, CPY-4; the scripts that don't compile across the real stacks went from 138 to 118; then MNU-17 to MNU-20 and VER-1 to VER-3, to 99), and HyperCard 1.x (done 2026-12-24, MHC-21).
Later or never: XCMD/XFCN, color resources, `snd` sounds, patterns, print settings.
