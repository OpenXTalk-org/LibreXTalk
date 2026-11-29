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

## 4. Next steps

1. With the bits known: read the stack, cards (`OT_PTR` lists), groups and backgrounds, buttons, fields (plain text first, style runs noted as not kept), scrollbars, images (embedded PNG, GIF, and JPEG kept as they are), graphics, players, audio and video clips, custom property sets, and the font table. Each with notes for what isn't kept: EPS, magnify and color palettes, widgets without a libreXTalk kind, behaviors, styled text, substacks (until libreXTalk has them).
2. Map OXT's model onto ours: a card may show several shared groups in OXT and one background here, so the first shared group becomes the background and the rest are noted (or the model grows; CLAUDE.md 5.17).
3. Export (5.12): the capability matrix, and writing REVO7000, with a warning before saving what will be lost.
