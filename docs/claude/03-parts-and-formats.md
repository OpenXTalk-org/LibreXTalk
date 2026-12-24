## 5. Architecture (continued)

### 5.10 Parts from `part ... end part` definitions (Decided)

**Design draft for review (2026-11-29):**
`docs/design/scripted-parts.md` (syntax, where definitions live, the message path through a definition, typed properties, `contains` composition, presentation roles, moving the standard kinds into `stdlib/parts.xt` in three steps, stack files, and six questions for the maintainer).
**Decided (maintainer, 2026-11-29):** the syntax is declarations (`property <name> default <value> [type <type>]` lines and a `contains ... end contains` block); the message path is the instance's own script, then its part definition, then the definitions it extends, then its owners (as LiveCode's behaviors); and definitions can also live in their own files, for sharing: proposed as `.xtpart` files of plain xTalk, loaded with `start using file ...` through the user-level permission check, and copied into each stack that uses them so it stays whole.

**Built (2026-11-29), step 1 (PRT-1 to PRT-6):**
`part <Name> [plural <P>] [extends <kind>] ... end part` at the top of any script (loose source or an object's script), with `property <name> [default <v>] [type <t>]` lines, a `contains ... end contains` block (`<kind> ["name"] [at x,y] [size w,h] [with prop v, ...]`), and handlers (PRT-1).
The registry is `World::parts` (`PartDef`, by lowercase name); a definition in an object's script replaces that script's earlier ones, and one in loaded source is seen everywhere (scoping to a stack is not built).
It extends a control kind (`part` by default) or another definition; a name may not be a built-in kind's.
Plurals are automatic (`s`, `es`, `ies`) unless given (Provisional, design question 4).
An instance is an object of the base kind with `Object::part` set (PRT-2): `create Counter "c1"`, `Counter "c1"`, `Counter 1`, `first Counter`, `the number of Counters` (instances of kinds that extend it count too), `the name` gives `Counter "c1"`; the parser knows registered kinds and those the same script defines, and where an object must come (after `of`, `to`, in `create`) an unknown word with a name, number, or `id` after it is a kind found at run time, so a script can use the kinds of a stack it opens.
Declared properties are custom properties with defaults and types (`text`, `number`, `integer`, `boolean`, `color`, `rect`, `point`, `array`, `data`), checked when set, listed in `the properties of`, and may not reuse a base kind's built-in property (PRT-3).
`choices "a,b,c"` lists the values an IDE offers for one, the fourth item of `the xtPropertyInfo`; a hint, not a check (PRT-22, maintainer 2026-12-22: the Inspector edits by menu where it can).
`contains` parts are created with each instance, placed from its top left; only parts that extend `group` contain (PRT-4).
Message path (PRT-5): at each object, its own script, then its definition, then the definitions that one extends, then the next owner; `me` is the instance; `pass` goes on from the stop after the running handler (`find_handler_from`, `stop_after`).
Stack files (PRT-6): the base kind's element with `xt-part="Counter"` (a third answer to design question 6: a reader without the definition keeps an ordinary group); existing instances keep their children when a definition changes (question 5, as proposed).
**Built (2026-11-29), part files (PRT-7, PRT-8):**
`start using file <path>` reads a `.xtpart` file through the host (`read_url`, so it may answer later, with the URL-3 permission), which must hold only `part ... end part` blocks; its kinds are seen by every stack (`PartDef::file`), loading it again replaces them, and a kind may not clash with another file's or an object script's.
`stop using file` removes them by file name; instances keep their kind mark (PRT-7).
Saving a stack copies the part files its instances use into it (`PartNode::part_files`, `<xt-partfile name="...">` holding the script, sorted); opening loads the copies before the stack's scripts are read, unless the file is loaded already, which wins, with a note in `the result` when the copy differs (PRT-8).
**Built (2026-11-29), step 2 (PRT-9):** the built-in kinds' properties are data: `World::kinds` (`KindRegistry`) holds each kind's `PropDecl`s (name, default, type, the same declarations a part definition makes), filled at startup from the old tables, which are now only its source; creating objects, saving defaults, "is this built in", and the true/false check (type `boolean`) all read it.
Behavior unchanged.
**Built (2026-11-29), step 3 (PRT-10):** the standard library's `stdlib/parts.xt` defines all twelve built-in kinds (`part button` ... `end part`, with `property` lines giving each property's default and, for true/false ones, `type boolean`); `stdlib::kinds()` reads them into the registry, which `Interpreter::new` gives the world before the first stack is made.
The prototype tables in `objects.rs` are gone; only the generic machinery is left there (the common, rect, color, and computed properties stay engine-level).
Only the library may define a built-in kind (a script gets the "built-in kind" error), and for now such a definition holds only properties.
`Interpreter::bare()` has an empty registry: kinds exist with no properties of their own (5.10).
**Kind words as data (built 2026-11-29, PRT-12):** each definition's first line gives the kind's words, `part card plural cards, cds synonyms cd`; `kind_of_word` reads them once from those lines (`stdlib::PARTS`, without the parser, which itself asks which words are kinds), and a test checks they match the old fixed list.
**Kinds registered by identifier (built 2026-12-09, PRT-14, maintainer):** `part piano kind "org.oxt.lxt.part.piano" extends group` registers the kind by a reverse-domain identifier, the default of its `widgetKind`; `create widget "p" as "org.oxt.lxt.part.piano"` makes one, and a widget saved with that kind opens as one (WID-3); the standard `svgIcon` is registered as `com.livecode.widget.svgpath`.
The `ObjKind` enum stays as the generic machinery.
Script-defined kinds can't have synonyms yet.
**The messages each kind receives (built 2026-12-17, PRT-16, maintainer):** a definition's `messages a, b` lines name the messages the engine and the page send to its instances; every control and the card receive the generic `part` kind's (mouse, keys, dragging, focus, IDE changes), each standard kind adds its own (field: typing and selection; button: menuPick; scrollbar: its scrolling; card: card, window, and application messages; stack: library ones), and a scripted kind adds its declared ones to its chain's and its base kind's; `the xtMessages of <object>` lists them. The lists come from OXT's Dictionary, each message's "Sent to" line, leaving out mobile, database, XML and widget-only ones. Planned next: the page sends a part only what its kind lists, and the Script Editor offers them as handlers.
**The base set every control has (built 2026-12-17, PRT-17, maintainer: "analogous to NSObject", as OXT's widget of no kind):** the generic `part` kind's property declarations go to every control kind (and backgrounds) first, a kind's own declaration of the same name winning with its default (a field's margins are 8); so far rect, visible, enabled, toolTip, lockLocation, cantSelect, cantDelete, showFocusBorder, traversalOn, altId, margins, with the Dictionary's defaults; `disabled` is the opposite of `enabled`, kept as enabled. Not yet: opaque, showBorder, threeD, and borderWidth, whose defaults differ by kind and change how controls are drawn, until OXT's own values are observed and the page draws them; behavior, ink, blendLevel, and layerMode until they do something.
  PRT-19 (2026-12-20): every control's `ink` and `blendLevel`, and a stack's `blendLevel`; names, defaults, and file numbers observed in OXT-Beyond (`inks.rs`). The page draws them with `mix-blend-mode` and `opacity`, copied SVG too; a card with an ink on it is isolated, so it doesn't mix with what is behind its window. Not yet: a card's own (an import leaves a note), the structural and bitwise inks, a system window's blendLevel.
  DIS-1 (maintainer, 2026-12-22): a disabled control of any kind is drawn at half its strength, on top of its blendLevel (`partOpacity` in `backend.mjs`); a disabled group dims what is inside it. To be checked against OXT-Beyond, which the maintainer believes draws it at 50% of its color.
  `disabled` is built on every control and on backgrounds, so setting it no longer warns that it isn't built (WRN-2; it was on the list by mistake, found 2026-12-22 by the Align & Distribute palette).
**Patterns (built 2026-12-20, PAT-1 to PAT-5; observed in OXT-Beyond):** PAT-1: each color slot has a pattern, an image's id; setting one of the two takes the other away, 0 or less is empty, `the patterns` is all eight.
  PAT-2: they are inherited as colors are; `the effective` looks at patterns alone, and the nearest of the pattern and the color is drawn (the last our choice, not observed).
  PAT-3: the view has a `patterns` array with the pictures of the fore, back, and hilite slots and their own size; the page tiles them from the object's corner, copied SVG too.
  PAT-4: in stack files the color flags' high byte names the slots, the count is the low four bits of the next word, and the ids follow as u32, the built-in 1 to 164 as 137 to 300.
  PAT-5 (maintainer, 2026-12-20): patterns 1 to 104 are images 137 to 240 of the MetaCard IDE's Patterns stack, in the picture pack (PIC-1), under its X11 notice; an image with that id in the object's own stack comes first, since ids start at 1 here (in OXT above 1000).
  PAT-6 (2026-12-20): the border, top, bottom, and shadow patterns are drawn where their colors would be, and the focus pattern as a ring 2 pixels wide; the page makes one SVG picture of them and lays it over the control with `border-image`.
  PAT-7 (maintainer, 2026-12-22: text filled with patterns and gradients): a field's or button's forePattern fills its text and a button's label, as the OXT Dictionary says it does on Unix (on Mac OS and Windows OXT draws text in the color only); the page lays the pattern as a first background layer clipped to the text, over the part's own face, and the text is transparent; a chunk with its own foreColor keeps it, the caret keeps the foreColor, and checkbox and radio labels, tabs, and menu buttons keep their color.
  OXT's Dictionary says the edge patterns have no effect on fields, graphics, and images; OXT-Beyond draws them there, and so do we (not images yet).
  Not yet: chosen text, markers, OXT's patterns 115 to 145 (not in that stack), a palette to pick one from, and painting with `the penPattern` and `the brushPattern`.
**Each kind's look, as OXT gives it (built 2026-12-17, PRT-18, observed in OXT-Beyond):** every control starts opaque, bordered, threeD, borderWidth 2, shadow false, shadowOffset 4; images aren't bordered, graphics and groups neither opaque nor bordered, and a field's style is rectangle. A button's or field's style and its opaque, showBorder, and shadow are one setting: the styles transparent, opaque, standard (button) or rectangle (field), and shadow set the three flags, and setting a flag of a control in one of those styles gives it the style the flags make (shadow, else transparent if not opaque, else opaque if not bordered, else standard or rectangle); other styles keep theirs. The page draws the flat shadow (offset, in the shadowColor) for buttons and fields, a rectangle button's bevel by default, and a group's border only with showBorder (BKD-4). HyperCard stacks open with threeD false and their styles' flags. Not yet: a graphic filled by its opaque (filled), group flags read from OXT stack files, the bevel on fields and other styles.
PRT-23 (maintainer, 2026-12-22: "every new graphic and other objects are getting embossed / beveled edges when they shouldn't get them, only a rectangle button style(s) / kind(s) should get those by default"): when the IDE starts (the Menubar stack's openStack), `xtFlatTemplates` sets the threeD of the templateField, templateGraphic, templateImage, and templateGroup to false, so new ones made with a tool or `create` come out flat; buttons keep threeD.
  The engine's own default stays OXT's (PRT-18), so imported stacks and scripts that read `the threeD` get what OXT gives; only the IDE's new parts change.
  The Tools palette resets the templates when a tool is picked, which brought threeD back, so it runs `xtFlatTemplates` again after each reset (maintainer reported 2026-12-24: new graphics were beveled again).

**Scrollbars (SCB-1, SCB-2, maintainer 2026-12-24: "scrollbars and Progress Bar shouldn't look the same, Progress bar doesn't get a thumb", and new ones were barely visible):** from OXT's dictionary ("style", "orientation").
SCB-1: a scrollbar's `style` is `scrollbar` (the default: a groove with a long thumb, a fifth of its length and at least 24 pixels; `thumbSize` isn't built yet), `scale` (a slider: a round thumb on a thin track, filled up to it), or `progress` (a thicker filled bar with no thumb, which the pointer and keys don't move).
SCB-2: its `orientation` is its shape, vertical when it is at least as tall as wide; it can't be set, and one a stack file stored is ignored. The Tools palette makes new scrollbars 200 by 20, so they come out horizontal.
Planned (maintainer, 2026-12-24): scrollbar kinds with more properties, such as a `thumbShapeSVGPath` or `thumbImage` to draw the thumb, from the maintainer's own OXT scrollbar widget.

**Edges (PRT-20, 2026-12-20, observed in OXT-Beyond):** with showBorder, buttons and graphics stand out (topColor above and left), fields and groups are pushed in (the other way round), all of them flat in the borderColor without threeD; round and menu buttons have none.
**Edges of images (PRT-24, observed in OXT-Beyond 9.7.1, 2026-12-24, a stack with an image, a player, and a scrollbar, each showBorder and threeD true, borderWidth 4, topColor red, bottomColor blue):** an image with showBorder stands out as a button does, drawn whenever it shows its border (new images don't); a player is pushed in as a field is; a scrollbar has no edges, in the system's own look.
  Images draw theirs as CSS borders, the picture inside them; players don't yet, as a new player shows its border and has no template the IDE could make flat (PRT-23), so they wait for `the templatePlayer`; without threeD an image's edges are the borderColor, as PRT-20's other parts (not observed for images).
  Our own choice: a button, field, or group nobody changed keeps the page's look, though its threeD is true, as existing stacks would all look different; its own topColor or bottomColor, a pattern for them, or (not a group) a borderWidth other than 2 turns the edges on.
  PRT-21 (maintainer, 2026-12-20: match OXT): a button's or field's flat shadow is inside its rect, the control smaller by the shadowOffset, moved down and right when it is negative; a field's formattedWidth and formattedHeight include the shadow, a button's don't. It never goes outside the rect, however small (maintainer, 2026-12-20): the offset leaves at least 4 pixels of the control, or half a smaller one, and borders and padding shrink to the room.

**Graphic effects (built 2026-12-17, FX-1 to FX-5, observed in OXT-Beyond):** every control has `dropShadow`, `innerShadow`, `outerGlow`, `innerGlow`, and `colorOverlay`, each an array of settings (`graphic_effects.rs`).
FX-1: the five are kept on controls; elsewhere such a name is an ordinary custom property.
FX-2: setting any key gives the effect all its keys at OXT's defaults (color 0,0,0, opacity 191, size 5, spread 0, filter box3pass, blendMode normal; shadows angle 60 and distance 5, the drop shadow knockout true; glows range 255; the inner glow source edge); keys are kept in lower case; numbers outside their range (opacity, size, spread, range 0 to 255; distance 0 to 359; angle 0 to 360) are brought within it, as OXT does; setting the effect to empty takes it away.
FX-3: the color reads back as red,green,blue whatever form it was set in; a word that isn't a color, or a number setting that isn't a number, is an error.
FX-4: the page draws each part's effects as one SVG filter on its drawn pixels, so they follow an oval's or a picture's outline (`effectsFilter` in `backend.mjs`): from the bottom the drop shadow, the outer glow, the part, the color overlay, the inner glow, the inner shadow; the angle is clockwise from the right with y down (OXT: angle 0 casts the shadow right, 90 down); size is the blur's reach, spread the part of it that stays solid, knockout hides the drop shadow behind see-through pixels; the filter kind and a glow's range change nothing, and blend modes other than multiply and colorDodge draw as normal.
**Gradients (built 2026-12-17, GRD-1 to GRD-5, observed in OXT-Beyond; slot gradients the maintainer's decision, 2026-12-17):** `gradients.rs`.
GRD-1: a graphic has `fillGradient` and `strokeGradient` (as in OXT, other objects' fillGradient is an error); every object with colors has a gradient for each color slot, `foreGradient`, `backGradient`, `hiliteGradient`, `borderGradient`, `topGradient`, `bottomGradient`, `shadowGradient`, `focusGradient` (the maintainer chose separate properties over letting a pattern property take a gradient, 2026-12-17); on a graphic, backGradient is the fillGradient and foreGradient the strokeGradient.
GRD-2: setting any key gives the gradient all nine, in OXT's order: quality normal, ramp `0.00000,255,255,255` then `1.00000,0,0,0,0` (white to transparent black), via the middle seven eighths down, mirror and wrap false, from the middle, to seven eighths across the middle, repeat 1, type linear.
GRD-3: each key is checked: type one of linear, radial, conical, diamond, spiral, xy, sqrtxy (lower case); quality normal or good; mirror and wrap true or false; repeat 1 to 255; points two numbers; ramp lines position,red,green,blue[,alpha], written with five decimals and whole numbers; other keys are kept as given; empty takes the gradient away.
GRD-4: a gradient's points move and stretch with its object's rect, as OXT's do.
GRD-5: the page draws a gradient as a picture made for the object's rect, as OXT draws each type (snapshots 2026-12-17): with the point in the gradient's axes (from 0, to 1 along x, via 1 along y), linear x, radial the distance, diamond max(|x|,|y|), xy |xy|, sqrtxy its root, conical the angle clockwise over a turn, spiral the distance less that, wrapped; repeat runs the ramp that many times, mirror reverses every other run, wrap repeats it past the ends, which otherwise keep the end colors. It is drawn for a graphic's fill and line (SVG patterns, or a box's background and border with its rounding), and for a part's or card's backGradient (a card's own, else its stack's); the other slots are kept, not drawn yet; quality changes nothing. A graphic's fill still comes from its backColor, not yet from `filled` (opaque) as in OXT, because existing stacks fill graphics that way.
GRD-7 (built 2026-12-17): while a graphic's editMode is fillGradient or strokeGradient and it has that gradient, the page shows handles at its from (square), to (round), and via (diamond) points, with lines from `from` to the other two, whatever the tool, as OXT's Dictionary describes; dragging one redraws the gradient as it goes, and on release the engine sets the point (`EditEvent::GradientPoint`), sends `xtEdited`, and records it for undo (`Step::Gradient`).
GRD-8 (built 2026-12-17): an array property set on a template, such as a fillGradient or a dropShadow, goes to the objects made from it, as its other properties do (TPL-3); a gradient's points then follow the new object's rect.
GRD-9 (maintainer, 2026-12-22: backGradient fills the background, foreGradient the text; no new word): a field's or button's own foreGradient fills its text and a button's label, the PAT-7 way, drawn for the object's rect as GRD-5 draws others and laid over any backGradient; with both a foreGradient and a forePattern, the gradient wins.
GRD-6 (built 2026-12-17): the OXT importer reads a graphic's gradients from the type section of its extended block (format 8.1, worked out by saving stacks from OXT-Beyond with one setting changed at a time; the stacks are test fixtures, `tests/oxt2/gradient-*.oxtstack`): section flag 2 the fillGradient, 4 the strokeGradient, in that order; each a byte with the type in its high half (linear 3 to sqrtxy 9, in the Dictionary's order) and wrap 1, mirror 2, quality good 4 in its low half, the repeat, the number of stops, from, to, and via as 2-byte numbers, and each stop as a 2-byte position (65535 is 1) and alpha, red, green, blue bytes.

FX-5: the OXT importer reads the effects from an object's extended block (format 8.1, worked out by saving stacks from OXT-Beyond with one setting changed at a time): a length, a mask (1 drop shadow, 2 inner shadow, 4 outer glow, 8 inner glow, 16 color overlay), then each effect present in the order drop shadow, outer glow, inner shadow, inner glow, color overlay, as opacity, red, green, blue bytes and bit-packed settings; a behavior before them is skipped by finding where length and mask agree. Blend modes are read as normal, multiply (1), and colorDodge (6); the others' numbers weren't observed.
Definitions get setProp and getProp for their instances' built-in properties, and the messages `OnCreate` and `OnLoad` (PRT-13, WID-2, WID-3, 2026-12-05).
Not yet: versions in part files, per-stack scope, roles, handlers and roles in the built-in kinds' definitions, kind names as data, `put Counter 1` and `the number of Counters` for kinds unknown when the script is read.

The standard part set (stack, background, card, group, button, field, scrollbar, image, graphic) is **not hard-coded**.
The standard library defines each part with the `part ... end part` syntax, and the engine creates the set at startup.
The core provides only generic object machinery: the arena, properties, children, scripts, the message path, and presentation-role declarations.

Consequences: `ObjKind` and the prototype tables in `objects.rs` become data loaded from part definitions (kind names registered at startup, resolved by the parser through a registry, like `the NAME`); a part definition declares its property schema (type, default, read-only, observers), allowed parents and children, system messages, and presentation role; user-defined parts use the same syntax (section 11 sketch); a bare-core build has no parts at all.

### 5.11 Bytecode cache and the extension model (Decided direction)

- The **source script is the truth.**
  Compiled bytecode may be cached (beside the source, inside a stack file, or inside a package), keyed by source hash, bytecode version, and the enabled syntax extensions.
  The engine **recompiles on the fly** whenever the source changes, the cache is missing or stale, or the engine version differs.
  The cache is never required for correctness.
- Use a versioned, hand-written binary format, or a small permissive library if one is clearly better. Do not add heavy dependencies to the core.
- **Extensibility goal:** libraries and extensions are written in xTalk itself, compile to cached bytecode modules, and can declare handlers, syntax, and parts. Trusted modules may call native primitives. This is "like LiveCode Builder, but without a secondary language."
- Open: whether speed-critical modules need a typed or low-level subset of xTalk (still one language, marked by pragmas or types) or whether native Rust modules cover that need.

### 5.12 Interoperability and stack formats (long-term goal)

- **Dialects, in priority order:**
  LiveCode and OpenXTalk; HyperCard's HyperTalk; OpenXION; then Tom Perry's WebTalk, SuperCard, Oracle Media Objects (MediaTalk), Macromedia Lingo, and others.
  Mechanism: **dialect profiles**, each a bundle of alias tables, syntax declarations, and library modules, plus importers and exporters.
- **Stack file formats:** the maintainer wants to import from and export to the formats OpenXTalk supports, described in `The OXT stack file formats.pdf`: binary REVO stacks (versions 2700, 5500, 7000, 8000, 8100; OXT writes 7000 unless a widget needs 8000), the older MetaCard header, and script-only stacks.
  For environments with fewer capabilities (HyperCard 2.4, MetaCard 2.7, and so on) the export must **downgrade as gracefully as possible and tell the user what will be lost** (for example OpenXTalk or LiveCode 8 widgets) before saving.
  Never drop data silently; keep the original where possible.
- Design needs: a capability matrix per format; a conversion report with three outcomes (lossless, degraded with a substitute, dropped); a warning before saving to an older format; the part definitions (5.10) carrying capability flags that importers and exporters consult.
- **Built (2026-11-29), step 1 (OXT-1 to OXT-4), `xt-stackfile/src/oxt.rs`, design in `docs/design/oxt-import.md`:** script-only stacks open completely (OXT-1); binary headers are read (REVO and MetaCard, versions, charset; newer, encrypted, and damaged files refused with the document's reasons) (OXT-2); typed values decode (OXT-3); and `PartNode::notes` is the loss report, shown in `the result` after `open stack` (OXT-4).
  **Built (2026-11-29), step 2 (OXT-5, OXT-6):** binary stacks of format 7000 and later are read: the per-kind flag bits and record details the PDF leaves unnumbered were observed from 41 sample stacks made in OpenXTalk Beyond 0.2.8-dp.2 by `tools/oxt-samples.livecodescript`, plus three of the maintainer's real stacks (button icons are bit 25, no margins bit 22) (`docs/design/oxt-import.md` 3a, 3b); reading must end at the end byte or nothing opens; scripts that don't compile are kept as text and listed in the notes (OXT-6, `PartNode::imported`); a property value libreXTalk refuses (an unknown X11 numbered color such as `Aquamarine3`) is left out with a note instead of refusing the stack, while libreXTalk's own files stay strict (OXT-10).
  **Built (2026-11-29), step 3 (OXT-8):** formats 2700 and 5500 too: legacy 8-bit strings in MacRoman or Latin-1, the unnamed custom property set inline in the header, scripts in the extended block or the long-script field, 5500's UTF-8 titles and tooltips, field text mixing 8-bit and UTF-16 runs, labels in UTF-16 for unicode-tagged fonts.
  Tried on about 260 `.rev` files from the maintainer's collection: 158 open; most others wait on graphic styles and menu modes (the second sample set), and 8 are encrypted.
  Data after the end byte (an appended web page, from one download site) is ignored with a note.
  **In the web page (2026-12-02):** the Open button and `answer file` keep a picked file's bytes, and `open stack` hands the engine bytes (`StackLibrary.openBytes`, WebAssembly `xt_reply_opened_data`), so binary `.oxtstack`, `.livecode`, `.rev`, and `.mc` stacks open there as in `xt`; the Open button's picker offers those extensions.
  **Tooltips and icons (2026-12-02, TIP-1, ICN-1):** every control has `toolTip` (the page's hover title), kept on import; buttons have `icon`, `armedIcon`, `hiliteIcon`, `disabledIcon`, and `visitedIcon` (image ids, in the PDF's order armed, disabled, hilite, icon, visited), kept on import; the view gives each icon's picture (`icons`), found by id in the button's stack, then the other stacks, and the page draws it above the label (the armed one while pressed, the hilite or disabled one in those states; visited isn't drawn yet).
  **Built-in icons (ICN-2, 2026-12-04):** MetaCard's 34 tool icons, ids 301 to 334, first in the engine, now in the picture pack (PIC-1).
  All 507 of its Icons stack come with libreXTalk since 2026-12-20 (maintainer), ids 301 to 608 and 801 to 999, as historical versions of the logos and icons they show.
  **Picture packs (PIC-1, PIC-2; maintainer, 2026-12-20: not in the engine, and out of an app that doesn't use them):** PIC-1: `web/pictures/metacard.tsv` has the icons, patterns, and cursors, with their license; the page gives it to the engine (`Interpreter::add_pictures`, `xt_pictures`) when it starts, and a later pack's picture takes the place of an earlier one's.
  PIC-2: a standalone carries only the pictures its stack's properties and plain `set` lines name (`web/pictures.mjs`), all of a kind when a script works the number out, or all with `--all-pictures`; with none, no license either.
  **Cursors (CUR-1 to CUR-3, 2026-12-20):** its 18 cursors too (ids 1 to 28, 16 to 23 the busy ball's turns).
  CUR-1: `the cursor` is in the view while a handler runs or `the lockCursor` is true; the page sets it apart from the drawing, so a cursor never redraws a card; `the defaultCursor` is for cards.
  CUR-2: names are the system's cursors, `busy` turns at each set, and a number is an image of the card's stack, then MetaCard's, then other stacks'.
  CUR-3: an image's `hotSpot`, kept in OXT files (two u16 after its picture).
  MetaCard's patterns: 137 to 240 are in its IDE too, in the Patterns stack, so that license covers those (corrected 2026-12-20; PAT-5); its Brushes stack has 101 to 136. The rest, up to 300, are only in the engine, and not ours.
  Icon ids that name no image in the stack (often LiveCode's own icon set) are kept and listed in the notes.
  **Substacks (2026-12-02, SUB-1 to SUB-3):** a substack is a stack whose parent is its mainstack (not one of its children, so cards and controls are found and counted as before): messages go on from it to the mainstack; `the mainStack` (settable, by name) and `the substacks`; saving one saves its mainstack's file, where it is a nested `<xt-stack>` after the mainstack's own objects; opening loads it without opening it; deleting the mainstack deletes it; no substacks of substacks.
  Imports keep the stack records after the mainstack as substacks; one that can't be read is left out with any after it, with a note, and the mainstack still opens.
  **Graphic shapes (2026-12-02, GRC-1, GRC-2):** graphics have `points` (card coordinates, one a line, an empty line between pieces; setting them fits the rect, moving or resizing the graphic or its group maps them; opening a stack keeps them as saved), `polySides`, `roundRadius`, `startArrow`, `endArrow`, and `arrowSize`; the page draws line, polygon (closed), curve (Catmull-Rom through the points), and regular as SVG, so imported shapes are no longer noted as drawn as rectangles.
  **Handles on points (EDM-12, 2026-12-05):** `the editMode` of a graphic (`none`, `polygon`, `strokeGradient`, `fillGradient`); with `polygon` the page shows a handle at each point, in any tool, and the engine moves the point on release (`EditEvent::Point`), with undo. SVG paths and their Bézier handlebars come next (`docs/design/graphic-paths.md`, GRC-3 to GRC-6).
  **SVG paths (GRC-3 to GRC-5, 2026-12-05):** `the SVGPath` of a graphic is SVG path data, read by `path.rs` (every command, errors by character) and kept as written; its box (curves and arcs included, `path_box`) goes to the page as `pathBox`, which stretches it to the rect with a `viewBox` and a line that keeps its width. Setting it empties `points` and setting `points` empties it (the last set wins). `fillRule` is `none`, `nonzero`, or `evenodd`. `the effective SVGPath` makes a path from the points (`path::from_points`, GRC-7), drawn inside the rect less half the line so it doesn't move; there's no way back. A path with no line is filled with its foreColor, and `maintainAspectRatio` keeps its shape (GRC-8, for `svgIcon`, `docs/design/widget-stand-ins.md`). `flipped` then `angle` turn the path before it's fitted (`path::turned_box`; the page uses an SVG `transform`, GRC-9).
  **Handles on paths (GRC-6, 2026-12-05):** with `editMode` `polygon`, a graphic with an SVG path shows a square handle on each point and a round one on each control point, with handlebars (`path::handles`); the view gives them on the card as `pathHandles`, placed by `path::Fit`, which fits the path as the page draws it.
  **Curving and adding points (GRC-11, GRC-12, 2026-12-05):** in `polygon` mode, Option-double-clicking a point (a plain double-click does nothing, maintainer 2026-12-05) makes it curved (its segments become `C` curves, control points a sixth of the line from the point before to the point after) or straight again (`path::toggle_curve`); a graphic keeps its points until a point is curved, then they become its path, where they were drawn, and the points are empty.
  Option-double-click on a graphic's line adds a point there: between two points, or by splitting a path's segment, a curve into two of the same shape (`path::add_point`); the page counts the two Option-presses itself, since the first may draw the card again.
  **Selected point and Option cursors (GRC-13, GRC-14, 2026-12-05):** the point an Option-double-click switched is selected (its handle filled) until a third click or a press elsewhere, kept only by the page; with Option held, the cursor over a point says it will be switched and near a line that a point will be added (`nearLine` and the drawn shape in `web/backend.mjs`, our own cursor drawings in `screen.css`).
  Dragging one asks the engine for a preview (`pathPreview`, nothing changed); on release `edit point` sets the path, written again by `path::move_handle` with each command's letter kept, and the rect follows at the same scale; undo takes both back (`Step::Shape`).
  **Angles (GRC-10, 2026-12-05):** `angle` and `startAngle` are 0 to 359 and `arcAngle` 0 to 360, as LiveCode keeps them (`svgIcon` keeps its angle as set, through its own handlers, in `xtAngleAsSet`); an oval's `startAngle` is its `angle`. A regular polygon's first corner is at 3 o'clock (it was at the top before) and the angle turns it clockwise; an oval with an `arcAngle` under 360 is an arc counterclockwise from its angle, or with a backColor a wedge (`shapePath`, style `arc`).
  **Menu modes (MNU-15):** a popup opens at the click, a cascade shows ▸ and opens to its right.
  **More real stacks open (2026-12-03, OXT-12):** windows with a custom shape, palette pictures (kept as PNGs, masks as their transparency), password-protected substacks (left out, the mainstack opens), repeated ids (renumbered), and color palette objects (plain parts).
  Not yet: MetaCard (below 2700), clips, paragraph styles, behaviors, export.
- **Mac HyperCard stacks (2026-12-05, MHC-1 to MHC-13), crate `xt-mhc-stak`, design in `docs/design/mhc-import.md`:** HyperCard 2.x stacks open: the reader is ported from HC (MIT, notice in `crates/xt-mhc-stak/LICENSE-HC`), and `xt_stackfile::decode` uses it for files with a `STAK` block.
  Cards in their list's order, backgrounds, buttons and fields with their flags (four inverted, some meaning different things by kind), field text with each card's own text for background fields, fonts, and scripts in MacRoman; `hcAddressing` is on.
  Parts get fresh ids, since HyperCard's are only unique on their card, and keep their HyperCard id as `hcID`, which scripts use with `hcAddressing` (MHC-11, OBJ-43, maintainer 2026-12-05).
  Apple's *HyperCard 10th Anniversary* and *HyperCard Basics 1* and *2* open, and match HC's own reader line for line; of the 85 stacks in the maintainer's "HC Stuff" folder, all 76 HyperCard 2.x ones open.
  Decided (maintainer, 2026-12-05): card and background pictures become images layered as in HyperCard, which don't count as parts.
  Card and background pictures (2026-12-23, MHC-14, MHC-15): WOBA bitmaps become PNG images marked `hcPicture`, at the bottom of their background or card; they aren't counted as parts, clicks go through them, and `showPict` (`show card picture`) shows and hides them.
  Icons (2026-12-23, MHC-16, MHC-17): a wrapped stack's `ICON`, `cicn`, and `ICN#` resources become images in an "Icons" substack, with their numbers as ids, so buttons find them; the notes list the icons buttons use that the stack doesn't hold (HyperCard's own), the `XCMD`s and `XFCN`s by name, and every resource not imported, by type.
  Sounds (2026-12-23, MHC-18): `snd ` resources become the stack's audioClips (WAV: 8- and 16-bit, mu-law; MACE and IMA noted, not decoded).
  Pictures (2026-12-23, MHC-19): `PICT` resources become images in a "Pictures" substack, a card each; `xt_image::decode_pict` reads QuickDraw pictures (versions 1 and 2, bitmaps, pixel maps, QuickTime JPEG, shapes); text isn't drawn and is noted.
  HyperCard 1.x stacks (2026-12-24, MHC-21) and HyperCard IIGS stacks (2026-12-24, MHC-26: the Mac's blocks little-endian; cards, parts, texts, and scripts; MHC-28: their 640-mode pictures in their color sets), the latter also straight from a ProDOS disk image (`.po`, `.2mg`, MAF-21).
  Not yet: styled text, palettes (`PLTE`) and other resources, IIGS parts' colors and resources, and some HyperTalk forms their scripts use.
- **Wrapped Mac files (2026-12-22, MAF-1 to MAF-9, maintainer: "HyperCard stack import from .img or sit and other classic compression and disk images"), crate `xt-macfile`, design in `docs/design/mac-archives.md`:** MacBinary I to III, BinHex 4.0, and AppleSingle are unwrapped into Mac files (name, type, creator, both forks), a wrapper inside a wrapper too, and disk images (DiskCopy 4.2, Apple partition maps, HFS volumes: MAF-10 to MAF-13), and StuffIt 1.5 archives (methods 0 to 3; 13, 15, and StuffIt 5 noted as not supported, since their only descriptions come from LGPL code: MAF-14 to MAF-17), and the first HyperCard stack inside opens, named for its Mac file; `the result` names the other stacks and files, and the resource fork's resources, which aren't imported yet.
  MAF-18 (maintainer, 2026-12-22): StuffIt 5 and methods 13 and 15, which no permissive source describes, go to the user's own `unar` as a separate program when the host can run one (the CLI, and the native app for its page), never bundled; see `docs/design/mac-archives.md`.

### 5.13 Generic `part`, resource objects, and synonyms (Decided direction)

- The standard kinds, all defined by `part ... end part` in the standard library (5.10): `stack`, `background`, `card`, `group`, `button`, `field`, `scrollbar`, `image`, `graphic`, plus the generic **`part`** and the **resource objects** `file`, `url`, `audioClip` (plural `audioClips`), and `videoClip` (plural `videoClips`).
  Also planned: the **`player`** and **`browser`** parts (5.19).
- **`part` is the generic kind.**
  `widget(s)` and `control(s)` are **synonyms for `part`**, as in OpenXTalk, which kept `control` for HyperCard compatibility.
  So `part 1 of card 1`, `control 2`, and `the number of widgets` all mean parts in general.
  A `button` is a more specific part.
  New kinds are defined with `part ... end part` (section 11).
- **Resource objects** have no presentation role (no rect, no visibility).
  They hold or reach data: audio and video clips belong to a stack and are stored with it; `file` and `url` are container-like (`put url "..." into x`, `put x into file "..."`).
  Open design points: ownership and storage of clips in stack files.
  **Files and urls (built 2026-11-29, URL-1 to URL-3):**
  `url "file:path"` reads text (UTF-8, CRLF read as line breaks), `url "binfile:path"` binary data (URL-1); `put ... into|after url ...` writes or appends (URL-2); the host reads and writes (`Host::read_url`, `write_url`, answering now or `Later`, so a browser can be asynchronous), and the engine does no I/O.
  **Permission (URL-3):** a file the person chose in `answer file` or `ask file`, or a file inside a folder chosen with `answer folder`, may be used at any user level; any other file, and any web address, needs level 6 (`Capability::Files`, `Capability::Network`).
  **Paths compared resolved (URL-7, audit S-2, 2026-12-16):** a path is inside a chosen folder only after `.` and `..` are worked out (and `\` read as `/`); one that climbs above its start is never inside; the engine can't follow links on disk, so a host that grants real folders must resolve links before it reads or writes.
  **Stack files too (URL-8, audit S-3, 2026-12-16):** `save stack ... as <path>` and `open stack <path>` (when the stack isn't already open) need the same permission as `url`; saving a stack back to its own file does not.
  `xt` reads and writes real files (`~` is the home folder); the web page reads the files the person picked (text and bytes) and keeps files scripts write in memory (WebAssembly `readUrl`/`writeUrl` requests, `xt_reply_data`).
  With everything allowed by default, a web page also reads `http:`/`https:` urls with `fetch`, within the browser's own rules (CORS).
  Open: `xt` fetching web addresses (needs a network library, a dependency decision); `delete file`, folder listings, `the defaultFolder`.
- The kind registry and the synonym table are data (5.10), so a dialect profile can add its own synonyms.

### 5.14 `the platform`, `the processor`, and `the environment` (Decided; built 2026-11-28)

These are **core language** features, fixed when the engine is built, read-only, and compared without regard to case.
They tell a script what the VM was built for and is running on, so libraries can choose the best implementation (for example, enabling the `applescript` and JavaScript-for-Automation languages only when `the platform` is `macOS`).

| Form | Values (initial; more as targets are added) |
|---|---|
| `the platform` | `macOS`, `Windows`, `Linux`, `Unix` (the BSDs and other Unix systems), `iOS`, `Android`, `HTML5`, and later `Wii`, `WiiU` |
| `the processor` | `X86_64`, `X86`, `Arm`, `Arm64`, `PowerPC`, `JS` (for HTML5) |
| `the environment` (later) | `command line` (the headless core, `xt`: no GUI backend), `development` (the IDE), `standalone application` (a fused app), `browser` (an HTML5 page), `mobile`, and possibly more such as `javavm` and `wasm`. Use LiveCode's exact spellings where it has them (it reports `command line`, `development`, and `standalone application`, as remembered; check its docs) |

**Built (PLT-1 to PLT-3):**
`the platform` and `the processor` from the build (`cfg!`), with the values in the table; WebAssembly for web pages reports `HTML5` and `JS`; WebAssembly for a WASI runtime (`wasm32-wasip1`, the test runs) reports `WASI`; the BSDs report `Unix`.
`the environment` from the new `Host::environment` (default `command line`; the web host says `browser`).
All three are read-only and compare without regard to case (`if the platform is "macos"`).

**`the environment` comes from the host, not the build** (maintainer, 2026-11-28): the same engine is `command line` under `xt` and `browser` in a page, so the `Host` reports it (a planned `Host` method).
**`command line` tells a script it runs on the headless core with no GUI backend guaranteed:**
`answer` and `ask` still work (the terminal asks), but nothing is drawn.
A script that wants a real dialog there can still use another language's dialogs through the shell, at a user level that allows the shell (5.21): AppleScript or JavaScript-for-Automation dialogs and alerts on macOS (`osascript`), or the GTK and Qt command-line dialog tools common on Linux (`zenity`, `kdialog`), choosing by `the platform`.

`the platform` and `the processor` are available without the standard library, because they come from build-time configuration (Rust `cfg(target_os)` and `cfg(target_arch)`), so they must also work in a `no_std` build.
Open: the exact value sets (whether each BSD reports `Unix` or its own name; whether Wii and the Wii U's Wii mode report the same; the processor name for WebAssembly builds that are not HTML5), and whether to add `the byteOrder`.

### 5.15 Nintendo Wii and Wii U PowerPC target (roadmap target)

The maintainer wants a Rust toolchain target for the **Wii and Wii U (PowerPC)** that produces **`.dol`** executables. What the assistant found while researching (verify before relying on it):

- The community crate **ogc-rs** (MIT) wraps devkitPro's libogc for Rust on the Wii. It is `no_std`, needs **nightly Rust** with the `rust-src` component, Clang, and the devkitPro toolchain. The same group, rust-wii, also has **luma**, described as a Rust rewrite of libogc.
- For the Wii U there is a **rust-wiiu** project (a book and the `wut` and `wups` crates).
  The Wii U's CPU is "Espresso", a 32-bit **big-endian** PowerPC; the recommended homebrew environment is Aroma; the toolchain is devkitPPC.
  The assistant believes native Wii U homebrew is packaged as `.rpx` (or `.wuhb`) and that **`.dol` files run on the Wii U only in its Wii compatibility mode** (vWii).
  Confirm this and decide whether `Wii` and `WiiU` are two targets (a `.dol` for Wii and vWii, and a native Wii U build).

**What this target requires of the project**

1. **A `no_std + alloc` core.**
   The Wii target has no Rust `std`.
   `librextalk-core` must compile with `#![no_std]` plus `alloc`, with a default-on `std` feature for the desktop.
   Concretely: `HashMap` becomes `hashbrown` (MIT or Apache-2.0) or `BTreeMap`; `Rc`, `String`, `Vec`, and `format!` come from `alloc`; trig and `ln`/`exp` come from `libm` (permissive) instead of `f64` methods; `std::time`, threads, `std::process`, and `std::io` live outside the core (the `Host` trait, the shell crate, the CLI); `XtError`'s `std::error::Error` impl is behind the `std` feature.
   This also serves the reducibility goal and WASM.
2. **Byte order is always explicit.**
   The Wii is big-endian.
   Every binary format (the bytecode cache, stack files, packaged payloads) defines its byte order (little-endian is suggested for files) and never relies on in-memory layout.
   Add a big-endian test run (for example PowerPC under QEMU, or the Dolphin emulator).
3. **No dynamic loading, no processes.** Extensions are statically registered (as already planned for iOS and WASM). `shell()` and `do ... as shell` are unavailable, and `the platform` says so.
4. **Small memory.** The engine and libraries should avoid large fixed buffers and keep the bytecode compact. Treat memory as tight (tens of megabytes).
5. **A console-specific backend** (`librextalk-backend-wii`, later `-wiiu`) that draws with the console's video API and maps the Wii Remote and GameCube controller to pointer and key events. Text entry needs an on-screen keyboard design.
6. **Packaging:** a nightly Rust build with `-Zbuild-std=core,alloc` and a custom target definition, linked with devkitPPC, converted to `.dol` with devkitPro's `elf2dol`, plus the metadata files the Homebrew Channel expects.
   CI needs a devkitPro container and a nightly job that is allowed to lag the stable jobs.
7. **Licensing:** ogc-rs is MIT. Check libogc, devkitPro, `wut`, and any other dependency against the `cargo-deny` policy before using it. Keep all console code in its own crates so the core stays clean.

### 5.16 Dialog forms of `ask` and `answer` (built; syntax Provisional)

Besides `answer "prompt" with "A" or "B"` and `ask "prompt" with "default"`, the forms below exist.
**All of them go through one `Host` method, `choose(&DialogRequest)`** (form, prompt, default, types), so adding a form never adds a method every host must write: a host matches the forms it can show.
The default `choose` suits a headless host: it accepts the suggested value, or cancels when there is none.
The terminal (`xt`) asks for a typed reply.
Provisional rule IDs: DLG-1 (the forms), DLG-2 (`it` and `the result`), DLG-3 (contextual parsing).

| Form | Dialog | Result |
|---|---|---|
| `answer file [prompt] [with folder] [of type t {or t}]` | choose an existing file | the path in `it`, empty if cancelled |
| `ask file [prompt] [with "default name"]` | choose a place to save a file | the path in `it` |
| `answer folder [prompt] [with folder]` | choose a folder | the path in `it` |
| `answer color` / `answer colour` `[with "default"]` | color picker | the color in `it` |
| `answer effect` | preview transition effects and pick one | the chosen visual-effect setting in `it` |
| `answer record` | sound-recording settings | sets the recording parameters used to record the next `audioClip` (see below); today the host's reply goes in `it` |

Cancelling puts empty in `it` and `Cancel` in `the result`.
The words are not reserved: `answer file` is the dialog only when the end of the line, `with`, `of`, or a prompt follows, so `answer file & "!"` still shows a variable named `file`.
**Recording (maintainer's direction, 2026-11-27; not built):**
`answer record` sets the parameters for recording sound, and a recording produces an `audioClip` built from them.
Proposed shape: the dialog's choices are kept as global properties (`the recordFormat`, `the recordRate`, `the recordChannels`, `the recordSampleSize`), which scripts may also set; a recording command (for example `record sound "name"` ... `stop recording`) records through the `Host`, behind a microphone permission like shell access, and creates an `audioClip` in the current stack holding the sample data, format, channels, sample size, and rate.
Those are the fields an OXT audio clip stores, so a recorded clip exports without loss.
A headless host cannot record and reports an error.
Needs binary values (clip data) and the generic `the NAME` resolution (5.3) first.

**Visual effects (maintainer's direction, 2026-11-27; not built):**
`answer effect` shows the available card-transition effects, lets the person preview them, and returns the chosen setting in `it` (empty and `Cancel` if cancelled).
The setting is meant to be used by a transition, so it should be text that the visual-effect syntax accepts as it is, for example `visual effect it` followed by `go next card`, or `go next card with visual effect it`.
Proposed: a setting is the effect name plus its options (speed, direction, and so on) in the same words a script would write (`dissolve fast`, `push left slowly`).
Effects are drawn by the toolkit backend; a headless host has no previews, and the terminal host takes a typed name.
(The `visual effect` command and the page's animations are built: VFX-1 to VFX-3, section 5.18.)

`answer files` (DLG-9, built 2026-12-02) gives the paths one a line; the page and the terminal give one file for now.
`answer program` (DLG-10, maintainer, 2026-12-24) picks a program: in the native app the system's open panel with only `.app` bundles on macOS (an `.app` is a folder, but the panel picks it as one file), `.exe`, `.com`, `.bat`, and `.cmd` on Windows, every file on Linux, starting in `/Applications`, `C:\Program Files`, or `/usr/bin`; the terminal asks for a path, and the page says it can't and cancels.
It grants no file access (URL-3), as the program is to run, not to read.
HyperCard 2's `answer program` chose a networked program for Apple events, which libreXTalk has no use for; the same words now do the thing a script needs here.
`pick` (PCK-1 to PCK-3, built 2026-12-10, from the MediaTalk Reference's Pick entry; maintainer: MediaTalk forms where they don't clash with OpenXTalk, which has no `pick`) is MediaTalk's list dialog: `pick [multiple] prompt from lines [with b1 [or b2 [or b3]]] [at x,y]`, through its own `Host::pick(&PickRequest)` (prompt, items, buttons, multiple, at) answered with `HostReply::Picked(button, lines)`, since its reply is a button and line numbers, unlike the dialog forms' text.
PCK-1: the list is lines (a trailing return makes no empty last line); one line, or several with `multiple`; it is parsed as `pick` only when the line has `from`, so a script's own `pick` handler still runs.
PCK-2: the last of one to three buttons is the default and puts the chosen line numbers in `it` (by commas, sorted, once each, those past the list dropped, one kept without `multiple`); with two buttons the first gives 0; with three the second gives 0 and the first -1; no `with` gives Cancel and OK (the Reference is silent; chosen so a person can decline); more than three was an error until PCK-4.
PCK-3: the default host presses the last button with nothing chosen; the terminal numbers the lines and reads numbers, Return alone pressing the first button; the page shows a list box (`select`, Shift and Command as a list field) with double-click and Return choosing; `at` is passed to the host but not used yet.
PCK-4 (maintainer, 2026-12-10): up to six buttons, past MediaTalk's three; counting back from the button before the last, they give 0, -1, -2 and so on (which is MediaTalk's rule for two and three); the page stacks three or more buttons in a column, full width, the default on top, as recent macOS alerts do, for `pick` and for `answer` alike; the terminal lists the buttons when there are more than two and presses one whose name is typed.
Open: LiveCode's `with type`, the list of effect names and options, the exact recording command and property names, how paths are written on each platform, and whether these move into the standard library once syntax declarations exist (5.9).
Paths returned by a dialog should count as permission to touch that file (5.13).

### 5.17 Our own stack file format (text form built; binary form planned)

**Built (2026-11-27):**
`save stack ... [as path]` and `open stack path` (SFM rules); the `xt-stackfile` crate with the `.xtstack.html` reader and writer (SFH rules); the `xt` program saves and opens real files.
How it fits together: the engine turns a stack into a `PartNode` tree of plain data (kind, id, non-default properties sorted, script, background id, children) and back, and hands trees to `Host::save_stack` and `Host::open_stack`; the host picks the format from the extension and does the file work.
So the core still has no I/O and no format code.
Details that are now fixed in code and tests:

- Ids are numbered per stack (OBJ-15), so the objects in an opened stack always keep their ids. Only the stack's own id must be unique in the engine: if another open stack has it, the opened stack gets a fresh stack id (SFM-3). This matches HyperCard, LiveCode, and the OXT format.
- A stack's `filename` is kept outside its properties, so it is not written into the file (SFM-6). `save this stack` reuses it. Opening a file that is already open goes to that stack instead of loading a second copy.
- **A stack named by its file's path (SFM-9, 2026-12-17, from MetaCard and LiveCode; needed by MetaCard's IDE for its preferences):** `stack "<path>"` reads the file into memory when no stack came from it yet, without opening a window, and then finds the stack read from that file; `there is a stack "<path>"` is true only when the file holds a stack.
- **Saving in OpenXTalk's format (OXT-20, maintainer, 2026-12-24: picked by the file name, format 8100):** `save ... as` a name ending in `.livecode`, `.oxtstack`, or `.rev` writes OpenXTalk's binary format 8100 (`oxt_write::write_stack`); `.xtstack.html` stays libreXTalk's own.
  The stack record, its cards, backgrounds as shared groups with each card's text and hilites (as OXT-Beyond lists them: every card that shows the background, last first, empty ones too), controls, substacks, the font table, and custom properties apart from the engine's (`Interpreter::export_stack_apart`), as a copy has them (CPY-11).
  Checked against 57 stacks OXT-Beyond saved (`tests/oxt`): read, opened, and written again, each gives OXT's bytes, but for the byte after each rect, which OXT works out and ignores when reading, a hidden stack's visible flag, the case of custom property names, and four differences listed in the test with why.
  A number in its own form is written as OXT's real (as `revUniqueID` is); a card button always has its hilite record; a stack, card, or control with no custom properties has no empty set; a scrollbar's thumb and range follow only when they aren't OXT's own (0 to 65535).
  What OXT has no place for comes as warnings, not in `the result` (a script checks that after saving): parts that are neither a player nor a widget, clips (not written yet), and stand-ins with no OnSave, which are saved with their kind alone.
  The import keeps what a save writes back: `labelWidth` and `menuLines` of buttons, a group's margins and `boundingRect` (2026-12-24).
  The IDE's File > Save Stack As... asks for the format (2026-12-24); a page keeps the bytes in the browser's storage, as the IDE's files are kept.
- **Colors from OpenXTalk files are triplets (OXT-21, maintainer, 2026-12-24):** a color without a name reads as `red,green,blue`, 0 to 255 each, as OpenXTalk gives an RGB color back and scripts expect, not as `#RRGGBB`; objects' colors and text runs alike.
- **A widget's state keeps its types (OXT-22, 2026-12-24):** a widget's `OnLoad` takes each value as the type it saved, and one of the wrong type stops it (observed in OXT-Beyond 9.7.1: a piano saved with its octaves as numbers opened with its default octaves; the maintainer's piano widget takes them as strings and its border width as a number).
  So in a widget's state, text stays a string, even `4`; a number, a whole number, or a boolean made as one (TYP-3) is written as one, and `true`/`false` as booleans.
  OXT's booleans and numbers are read back as made that way, so a widget from an OXT stack saves as it came; `is strictly` answers for them as in OXT.
  A stand-in's `OnSave` gives each value its type: the piano's octaves as text, its border width by arithmetic (`+ 0`), its border color black when it has none of its own.
- **A control's borderWidth (OXT-23, 2026-12-24, observed in OXT-Beyond 9.7.1: one button saved at 0, 2, and 7, with the maintainer's approval):** OXT saves it as a byte right after the rect, with bit 14 of the word before the rect, and only when it isn't 2; the reader keeps it as the control's `borderWidth` (it skipped the byte before), and the writer writes it the same way for every control but a stack and a card.
  The three files are `crates/xt-stackfile/tests/oxt2/button-borderWidth-*.oxtstack`.
  Seen alongside: OXT keeps `stackID` in a stack's `cREVGeometryCache` as an integer, which libreXTalk writes back as a number (a real), as with the known custom properties of OXT-20; both read as the number.
- **A failed save goes on (SFM-10, 2026-12-17, as MetaCard's and LiveCode's scripts expect):** `save` leaves the reason in `the result` (empty after a save that worked), and the host gets a warning, instead of stopping the script.
- A stack whose file holds no name takes the file's name, without a `.stak` ending (SFM-8, 2026-12-05), as a HyperCard stack's name is its file name.
- A stack opens completely or not at all: a missing background removes it again.
  A script that doesn't compile doesn't (OXT-18, 2026-12-24): as for an imported stack (OXT-6), its text is kept and the result says why it doesn't run, as OpenXTalk opens any stack; before, a saved copy of an imported HyperCard stack couldn't be opened again.
  A handler that doesn't compile is commented out instead, so the rest of its script runs (OXT-19, maintainer, 2026-12-24): each line behind `-- `, after a line `-- libreXTalk commented this handler out: it doesn't compile here (<the error>)`; the handlers go one at a time until the rest compiles, the script keeps the commented text, and the result names each one.
  Whole handlers, not lines (maintainer, 2026-12-24): a line taken out of an `if` or `repeat` could leave the handler broken anyway.
  An error outside any handler, or a script still not compiling, is kept as OXT-6 says.
- In the HTML: attributes in a fixed order (`id`, `xt-background` for a card, `name`, then the rest sorted); a property whose name means something in HTML (`style`, `title`, `hidden`, anything starting with `on`) is written with an `xt-` prefix, so it never becomes CSS or browser script, and a bare one in a hand-edited file is refused (SFH-4); scripts are written verbatim at the left margin inside `<script type="text/x-xtalk">`, or inside an escaped `<template data-xt="script">` if they contain `</script` or `<!--` (SFH-5); a field's text is one `<p>` per line (SFH-6); `<meta name="xt-format" content="1">` versions the form, and newer versions are refused (SFH-9).
  The reader accepts hand edits (any quoting, comments, other HTML elements around the `xt-` ones) and reports mistakes with a line number.
- Array-valued custom properties are `<xt-prop name="k" type="array">` elements holding prettified JSON (SFH-7); the JSON keeps keys as written, nested arrays, sequences, and exact digits, so it reads back unchanged.
- **Binary data (built 2026-11-29, SFH-10):** a binary property is written as `<xt-prop name="k" type="data">` holding base64, 76 characters a line, and read back exactly.
- **Styled fields (SFH-11, 2026-12-02):** a styled field's lines are written as its htmlText paragraphs (`<p>a <b>cat</b></p>`), which a browser shows styled; a field whose paragraphs hold tags reads back styled.
- Not yet: clip samples (audio and video), the browser preview script (5.18), the binary form. (Substacks are built, SUB-3.)

**Design:**

- One in-memory **stack document** model (a new crate) that every format converts to and from: our text form, our binary form, OXT REVO, later HyperCard. File access goes through the `Host`.
- **Text form**: a valid HTML5 document.
  Parts are custom elements with an `xt-` prefix (`<xt-stack>`, `<xt-card>`, `<xt-button>`, `<xt-audioclip>`); scripts are `<script type="text/x-xtalk">`; binary resources are base64 data URLs wrapped at 76 columns; custom properties keep their types (so OXT typed values round-trip); field text is HTML paragraphs and spans.
  Output is deterministic (fixed attribute order, only non-default properties, LF endings) so diffs are small.
  An optional, never-changing preview script lays parts out from `rect` in a browser.
- **Binary form**: the same model, little-endian, length-prefixed records a reader can skip, raw blobs, optional bytecode cache section (5.11). Text and binary must round-trip into each other.
- **Foreign records**: parts we do not model (EPS, palettes, players for now, widgets whose extension is missing) are listed in the loss report; whether their raw bytes are also preserved for a lossless OXT round trip is open.
- **Model gap**: OXT lets a card show several shared groups; ours gives each card one background. Proposed: allow several shared groups per card, with `background` as the HyperCard case.
- **File extensions (Decided):** `.xtstack` is the binary form; `.xtstack.html` is the text form, which a browser opens with a double-click and which can carry the engine (5.18).
  **URL-9 (2026-12-17):** `delete file <path>` and `delete folder <path>` (an empty folder), through the host's `delete_path`; a failure leaves the reason in `the result`, and the script goes on (MetaCard). The `xt` program deletes; other hosts say they can't yet.
  **URL-10 (2026-12-18), as OXT-Beyond 9.7.1 does (observed 2026-12-18):** a `file:` or `binfile:` url that can't be read or written is no error: a read gives empty, and `the result` is "can't open file" (empty when it worked); a failed `delete file` or `delete folder` leaves "can't delete that file", a failed `create folder` "can't create that directory"; `the sysError` (SYS-1) has the system's number. Web addresses still stop with the host's error (not yet checked against OpenXTalk). OXT's `create folder` doesn't make the folders above (its sysError is then 2); ours does (URL-5).
  **URL-11 (maintainer, 2026-12-18: clear error reports are a design goal):** each URL-10 failure also sends the host a warning with the reason in plain words (`xt`: "there is no such file or folder", "permission denied", "it is a folder, not a file", "the folder it goes in doesn't exist"), so the IDE and `xt run --warnings` show why; the result keeps OpenXTalk's words for scripts that test them. The standard library's own requests don't warn: it checks the result itself, and reads files that may not exist yet, such as a person's snippets (2026-12-18).
  **VFS-1 (maintainer, 2026-12-18: "give virtual filesystem real folders"):** the page's file store (`web/library.mjs`) has folders as a disk does: `create folder` makes one with the folders above it (URL-5), kept in the browser's storage under `/preferences` and `/support`; a folder is there once made or while something is in it; `the files` and `the folders` list what is directly in one; `delete folder` removes an empty one; a file can't be written into a folder that isn't there; the top (plain names and `/name`) and the kept folders always exist.
  The `Host` trait's `path_exists`, `create_folder`, and `delete_path` may answer later (`Pending`), so the page and the native app (`exists`, `createFolder`, `deletePath` requests; real disk for full paths) answer `there is a file`, `set the defaultFolder`, and `open stack` truly; before, the page's `there is a file` was always false.
  **VFS-2 (maintainer, 2026-12-18, the name "xtVFS"):** in the native apps the page's store is the folder `/xtVFS`, beside the real disk, as a file system is mounted; `specialFolderPath("xtVFS")` gives it (`/` in a browser), and the app's `the defaultFolder` starts there, so relative paths and plain names go to the store as before and `set the defaultFolder` switches between it and the disk.
  The IDE's `preferences` and `support` folders are `/xtVFS/preferences` and `/xtVFS/support` there; before, they named `/preferences` on the real disk, which can't be written, so the native IDE kept nothing.
  The store treats `name` and `/name` as the same file, since its top is one folder.
  **VFS-3 (maintainer, 2026-12-18: "the rest of the specialFolder paths should work too"; `resources` instead of a new `stackPath`):** `specialFolderPath("resources")` is the default stack's folder (or its main stack's), as OXT-Beyond 9.7.1 gives it (observed 2026-12-18: no `/resources` added, no slash at the end), or the program's folder for a stack never saved; `system`, `start`, `cache`, `library`, and the macOS four-letter codes are known; an unknown name gives empty and "folder not found" in the result (with `return ... for error`, HND-18); the native apps pass the system's folders to the page (`xtNativeApp.folders`).
