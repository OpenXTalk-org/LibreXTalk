## 5. Architecture (continued)

### 5.21 User levels (maintainer's direction, 2026-11-28; design proposal, not built)

HyperCard had `the userLevel`, 1 to 5 (Browsing, Typing, Painting, Authoring, Scripting): each level let a person do more, and the tools and menus followed. libreXTalk brings the idea back for two reasons: **safety** (a beginner's stack, or a stack someone downloaded, cannot use features that could do harm) and **learning** (a beginner meets a small, friendly language first and grows into the rest).

**Proposal (names and numbers open):**

**Levels 1 to 5 are HyperCard's, with its names and meanings** (maintainer, 2026-11-28), so `set the userLevel to 5` in an old stack means what it always did:

| Level | Name | What a person can do |
|---|---|---|
| 1 | Browsing | use stacks: click buttons, go between cards |
| 2 | Typing | also type into fields |
| 3 | Painting | also draw (graphics, painting tools when they exist) |
| 4 | Authoring | also create, move, and delete parts, cards, and backgrounds |
| 5 | Scripting | also write and change scripts, with HyperTalk's reach: everything inside the stack, plus saving and opening stacks and the files and URLs the person picks in dialogs |
| 6 | Advanced scripting (name open) | everything else: `shell()` and `do ... as` shells, JavaScript in the page (5.19), any file or URL without a dialog, and later externals and foreign calls |

The powers HyperCard never had (shells, JavaScript, foreign code) sit above level 5, so a HyperCard-level stack can never reach them.
The maintainer's "beginner" and "novice" ideas (a gentler language and fewer features for the newest scripters) could be a scripting **profile** within level 5, for example beginner and novice profiles that hide advanced syntax and give more hints, rather than more numbered levels; open.

**Built (2026-11-29), first step (ULV-1 to ULV-4):**
`the userLevel`, 1 to 6, with HyperCard's names for 1 to 5 and `Advanced` for 6 (Provisional) (ULV-1).
**By default everything is allowed (Decided, maintainer 2026-11-29):** the level is meant to be set optionally, for example by an educator in a classroom, not to limit anyone by default.
The host's ceiling (`Host::user_level_ceiling`) is 6 unless lowered: in `xt` with `--max-user-level N` (prompt or `xt run`), in a web page with the address setting `?maxUserLevel=N` (host info `maxUserLevel`).
The level starts at the ceiling; a script may lower it and raise it again, never above the ceiling, so a stack can't undo an educator's limit (ULV-2).
A program's own permissions stay separate: shell commands still need `xt --allow-shell` or the prompt, and a browser has none.
One capability gate (`Interpreter::require`, `Capability`): shell commands need level 6, and still the host's `allow_shell` too; a refusal names what was needed and either how to raise the level or that this program doesn't allow it (ULV-3).
The view gives the backend the level; at Browsing the page makes fields read-only for the person, while scripts can still change them (ULV-4).
Levels 1 to 5 limit the person, as in HyperCard, not what a stack's scripts do to the stack.
Not yet: the painting, authoring, and scripting tools the levels will govern; JavaScript, files, and foreign code at level 6; a stack declaring the level it needs; the beginner and novice profiles.

**How it works, proposed (the rest):**

- **One capability gate.**
  Each level is a named set of capabilities (shell, files, network, JavaScript, external code, deleting objects, and so on).
  Every risky feature asks one engine check, which generalizes today's `Host::allow_shell`: the feature runs only if the current level allows it **and** the host allows it.
- **The host sets the ceiling; scripts can only lower it.**
  (As built: the ceiling is 6 by default and lowered only on purpose, for example by an educator.)
  `the userLevel` is readable by any script and settable by scripts, but never above the ceiling the host chose.
  Otherwise a downloaded stack could raise its own level to switch the shell back on.
  The IDE lets the person change the ceiling (with an explanation of what each level allows); a fused standalone app fixes it when it is built.
- **Friendly refusals.**
  A feature above the level is an error that says what was refused, why, and what to do: "Shell commands are turned off at the Beginner scripting level.
  A grown-up can raise the user level in Preferences." The check happens when the script runs, and ideally also when it is compiled, so the script editor can warn early.
- **Lenient at low levels.** Beginner levels run in the lenient mode (5.7), which avoids errors where it can, and give error messages with hints and examples. Advanced levels may choose strict mode.
- **The IDE follows the level.** Tools, menus, and property inspectors show only what the level allows, as HyperCard's did; this is separate from the browse and edit tool modes, which choose what a click does.
- **Headless and tests:** every program defaults to level 6 (Decided 2026-11-29); `xt run` still needs `--allow-shell` for shell commands, which is the program's own permission, separate from the level.

**Open:** the name of level 6, and the beginner and novice profiles inside level 5; whether the levels are a strict ladder or a set of switches with presets; the exact capability list; whether a stack can declare the level it needs ("this stack needs Novice scripting"); how this meets strict and lenient mode (5.7) and reserved words (5.8); and a beginner-first help system (examples in the error messages, a guided first stack).

### 5.22 Colors (maintainer's direction, 2026-11-28; design, not built)

Every color property (`foreColor`, `backColor`, `hiliteColor`, `borderColor`, and the rest) and `answer color` accept the color formats the LiveCode Community engine does, plus LCB's floating-point form.

| Form | Example | Meaning |
|---|---|---|
| Hexadecimal | `#FF0000` | red, green, blue, two hex digits each (as `answer color` returns today). Proposed also: `#RGB` and `#RRGGBBAA` with alpha; check what LiveCode accepts |
| Color name | `red`, `LightSteelBlue`, `lightblue3`, `gray50` | every name OpenXTalk knows, with its values as observed in OXT-Beyond (CLR-3, 2026-12-17): MetaCard's early-1990s values, which differ from today's X11 `rgb.txt` for many names (`brown` is 152,5,23; `gray50` is 128); then X11's or CSS's for names OpenXTalk lacks (`rebeccapurple`); case and spaces ignored, so `light steel blue` works too |
| Triplet | `255,0,0` | red, green, blue as whole numbers 0 to 255 |
| RGBA | `255,0,0,128` | the same plus alpha (opacity), 0 to 255 |
| Floating point (as in LCB) | `1.0,0,0,0.5` | red, green, blue, and alpha from 0.0 to 1.0: here full red, half transparent over whatever is underneath |

- **Colors by number (CLR-23, 2026-12-26, observed in OXT-Beyond 9.7.1):** `firstColor` to `eighthColor` are synonyms for the colors in the order `the colors` lists them (`firstColor` is `foreColor`), and `hilitedIcon` is `hiliteIcon`.
- **Telling triplets from floating point (proposed):**
  `1,0,0` reads either as almost-black (0 to 255) or as full red (0.0 to 1.0).
  Rule: a color given as an **array** of three or four numbers, such as the list literal `[1.0, 0, 0, 0.5]` (LCB passes colors as a list), is always floating point; a color given as **text** is 0 to 255, unless any component has a decimal point (`1.0,0,0,0.5`), in which case it is floating point.
  Alpha defaults to fully opaque.
- **Inside the engine, each channel is a ratio from 0.0 to 1.0, used like a percentage** (Decided, maintainer 2026-11-28).
  The engine (or the backend) multiplies the ratio by the range the output channel actually has: with 8 bits per channel (0 to 255), 0.5 gives a red value of 127; with 16 bits per channel (0 to 65535), the same ratio gives 32767.
  So one stored color drives 8-bit screens, 16-bit-per-channel output, and HDR alike, and the OXT format's 16-bit colors (three `u16`, per the format PDF) fit without loss.
  - Converting: the result is rounded down, as in the maintainer's example (0.5 x 255 = 127.5 gives 127), with a tiny tolerance so that whole numbers come back exactly: 127 set as a 0-to-255 value is stored as 127/255 and must give 127 again, not 126 from floating-point error.
    Inputs in other ranges become ratios the same way (`n / 255` for 8-bit forms and hex, `n / 65535` for 16-bit stack data).
  - Ratios stay within 0.0 to 1.0: values outside are an error (or clamped; open). Wider or HDR output comes from the range the ratio is multiplied by, not from values above 1.0. Open: a color-space setting (sRGB by default; later Display P3 or Rec. 2020).
  - Storage type: `f64` per channel (proposed), which holds 16-bit values exactly.
- **What a color property gives back (open):** the form it was set in (as LiveCode returns a color name when one was set), or one canonical form. Probably the form it was set in, so `set the foreColor to "navy"` reads back `navy`.
- **Named color lists:** the built-in names come from the X11 list (the X11 `rgb.txt`, believed to be under the permissive X11/MIT license; check, and record it in the source register).
- **FILL and STROKE in the Tools palette (GSW-1, maintainer 2026-12-17/18, as image editors have them):** the Graphics section's only color swatches are FILL and STROKE (BORDER and a separate GRAD were taken out). FILL is a color or a gradient, the templateGraphic's backColor or fillGradient, and shows the gradient when there is one; either can be none, shown with a red slash. A click picks a color (for FILL, in place of its gradient); Option-click resets it to none. Gradients come from the Color Swatches palette's Gradients tab (SWL-5).
- **Widths and shapes from menus (TL-6, maintainer 2026-12-18: "those arrow boxes aren't good"):** the Tools palette's LINE W, BDR W, and paint-line swatches show their width with a ▾ and open a popup menu of widths (None, 1 to 40 px, within each one's range), the one in use checked; the brush, spray, and eraser swatches show their shape and open a grid of the 36 shapes, a stack menu (MNU-28, stack "Tool Shapes", made once), the one in use outlined. Option-click goes back to the default. The shapes are drawn as SVG from their 32 by 32 masks, a rectangle for each run of set pixels, since the engine doesn't draw `maskData` yet.
- **The widths' icon and any width (TL-12, maintainer 2026-12-22):** LINE W, BDR W, and the paint LINE W swatches show OXTide's `LineSize` icon beside the width (one icon for all three: a line's width and a border's are the same thing).
  TL-12 (2026-12-22, maintainer, seen in Safari and Firefox on macOS 26): the width icons, their numbers, and the swatch labels are dark (40,40,40) on a light palette and light (235,235,235) on a dark one, by the palette's effective stackAppearance (THM-4), and are drawn again on systemAppearanceChanged; before, they were always dark and vanished on a dark window.
  Their menu ends with Other..., which asks for any width; widths go up to 100.
- **Draw Filled (TL-13, maintainer 2026-12-22: "like HyperCard"):** the paint section's FILLED swatch turns the global `the filled` on and off, as HyperCard's Options > Draw Filled did: the paint tools' shapes from then on are filled, or hollow; it shows a square, dark while on.
  The graphic shapes have no such switch: their FILL swatch set to none draws them unfilled.
- **OXTide icons for the shape tools (TL-14, maintainer 2026-12-22):** Polygon uses OXTide's IregularPolygon, Reg. Polygon its Graphic-polygon, and Curve its Graphic-curvedraw, in the graphic and paint sections alike; OXTide gained PenTool (the maintainer's outline pen, a modified Material Icons pen), the icon and cursor of the Pen tool (PEN-1, PEN-2) after Curve in the graphic section.
**Tool icons and cursors from OXTide (TL-15, maintainer, 2026-12-22):** the Tools palette's Browse, Brush, Spray Can, Eraser, and Paint Bucket use OXTide's Browse, Brush, Airbrush, Eraser, and bucket-outline icons.
  The spray can, the paint bucket, and the browse hand are also the cursors (black with a white edge; hot spots at the spray's cloud, the bucket's drip, the fingertip); the view's `toolCursor` names them and the page draws them.
  The hand shows over cards with the browse tool on the development page only, below a script's cursor, the defaultCursor, and a field's I-beam; a standalone keeps the arrow, as OpenXTalk does.
  The brush and eraser keep their shapes as cursors (PNT-23), so the person sees what a stroke covers (maintainer, 2026-12-22).
- **Color swatch lists (SWL-1 to SWL-4, maintainer 2026-12-17):** a Color Swatches palette (`web/swatches.xtstack.html`, Tools > Color Swatches), after the maintainer's own color swatches stack for OpenXTalk.
- **Swatch names (SWL-6, maintainer 2026-12-18):** a swatch's tooltip is its name and numbers (`navy (0,0,128)`): the name its palette file gives, unless that is only hexadecimal, else the engine's name for that color (by `the backPixel`, CLR-7; the shortest name without a number), else the numbers alone.
- **More lists and a palettes folder (SWL-7, maintainer 2026-12-18: "the engine's colors ... and CSS2 web colors, and a folder like the SVG icons for GIMP .gpl palettes"):** the Lists menu has "libreXTalk Colors", every color the engine names (`the colorNames`), once each by its SWL-6 name, grays first and then by hue; and the palettes in `web/palettes/` (`swatchesFolderPath()`, "palettes/" beside the IDE's stacks, as `xtIconFolder()` is for icons), whose `index.txt` names its `.gpl` files since a web page can't list a folder; the single-file bundle carries them (`XT_PALETTES`). The folder starts with "CSS2 Web Colors" (HTML 4's 16 keywords and CSS 2.1's orange); only palettes that may be shared go there. A long list gets smaller swatches, down to 10 pixels, so the palette stays shorter than a screen.
- **Recolor an image (SWL-9, maintainer 2026-12-19):** the Lists menu's "Recolor the Selected Image" makes the list shown the color table of the selected images, each swatch in its place (IMG-14).
  SWL-1: its Lists menu has the built-in lists, the lists opened, and Open GIMP Palette File...; it shows a list's colors as squares with their names as tooltips.
  SWL-2: lists are GIMP palette files (`.gpl`): "GIMP Palette", optional `Name:` and `Columns:` lines, `#` comments, then `red green blue name` lines (0 to 255); other lines are skipped, and a file whose first line isn't "GIMP Palette" is refused. `.gpl` is GIMP's name for this plain-text format and has nothing to do with the GNU GPL license: a palette file carries whatever terms its own author gave it.
  SWL-3: the built-in lists are libreXTalk's own, computed (Web Safe, Grays, Primaries, Hues) or written from published hardware facts (CGA); palette files that ship with GIMP or Inkscape, or come from websites, are not bundled, but anyone can open their own.
  SWL-4: a click on a swatch sets the selected objects' backColor (Shift: foreColor), or with nothing selected the Tools palette's FILL (Shift: STROKE); a swatch dragged onto a control in another window sets that control's backColor (Shift: foreColor), found by `controlAtScreenLoc` when the drag ends, with the color as private drag data so fields passed over don't take it as text.
  SWL-10 (maintainer, 2026-12-31): a color dropped where there is no control sets the backColor (Shift: foreColor) of the card shown.
  SWL-11 (maintainer, 2026-12-31): the first tile of every list, No Color (white with a red slash), sets the color (Shift: foreColor) to empty, so the object has its owner's; it empties a graphic's gradient too.
  SWL-12 (maintainer, 2026-12-31): the tiles and a card's gradient are made without the Tools palette's fill, line, and border (`swatchesPlain`), which reach every new graphic through the templateGraphic: after a gradient was chosen, every color swatch showed it.
  SWL-13 (maintainer, 2026-12-31): a click on a swatch fills only selected objects of a topLevel stack that can be modified (`swatchesTargets`, by `xtTakesParts`), as a drop does (IDE-27): a palette's own objects take no color until it is made topLevel; with nothing else selected the color goes to the Tools palette.
  SWL-14 (maintainer, 2026-12-31): after the fourteen, the ten linear gradients again from edge to edge, horizontal (left to right) and vertical (top to bottom); the plain ones keep the points a new gradient gets, from the middle (GRD-2). A gradient line may end with where it runs, the from, to, and via points as parts of the rect (`xtGradientFrom` in `ide.xt`, which the Tools palette's FILL uses too), and the selected graphic's gradient is added with its own.
  SWL-15 (maintainer, 2026-12-31): after No Color come two tiles of the Tools palette's FILL color fading to none, horizontal and vertical (black when FILL has no color), drawn again when FILL changes (`swatchesFillChanged`); the clear stop keeps the color's red, green, and blue. A tile whose gradient has a clear or see-through stop has a checkerboard behind it.
  A gradient goes in a graphic that fills the card, behind its controls ("Card gradient", its `cCardGradient` true, `lockLocation` true), because cards have no gradient in OpenXTalk and the others; another gradient replaces it, and a color removes it.
  Swatches follow IDE-27: only a stack whose mode is 1 takes one. Escape gives a drag up.
  SWL-5 (maintainer 2026-12-17: gradients belong with the color swatches): a Colors and a Gradients tab. The Gradients tab shows fourteen gradients of libreXTalk's own, then the ones added with Lists > Add the Selected Graphic's Gradient (kept in the palette's `cGradients`). A click on one sets the selected objects' backGradient (a graphic's fillGradient), making them opaque, or with Shift their foreGradient (a graphic's strokeGradient); with nothing selected it sets the Tools palette's FILL. Dragged onto a control, it sets that control's backGradient (Shift: foreGradient).
  Later, more named swatch lists can be added from GIMP palette files (`.gpl`, a plain-text format of `R G B name` lines) and from OS color lists, such as the macOS system color lists (`NSColorList`).
  Proposed: a `colorNames` function, as in LiveCode, listing the names known.
- **GIMP gradient files (SWL-8, 2026-12-18, the backlog's "reading GIMP .ggr files"):** the Gradients tab reads `.ggr` files (GIMP's gradient format, not the GPL license) that the palettes folder's `index.txt` lists, after the built-in gradients, and "Open GIMP Gradient File (.ggr)..." in its menu adds one the person chooses.
  Each segment gives stops at its left end, its middle (its two colors half and half), and its right end; GIMP's curved, sine, and sphere blends and HSV blending are drawn as straight blends between those stops.
  `web/palettes/librextalk-dawn.ggr` is libreXTalk's own example.
- **Backends:** the HTML5 backend writes colors as CSS `rgb()`/`color()` values, which accept floating point and wide-gamut color spaces; drawn backends work in float.
- **OXT import and export:** stored colors (`u16` triplets plus color names) and blend levels map onto float RGBA and back; gradients store `0xAARRGGBB` words (format PDF).

### 5.23 Windows in the browser: the renderer as window manager (maintainer's direction, 2026-11-28; design, not built)

On a desktop, the operating system's window manager draws window frames and moves windows; the engine only asks.
In a web page there is none: **the screen is the browser window** (its viewport), and the HTML5 backend must be the window manager itself.
The same holds for any target with no window manager (the Wii, 5.15), so this belongs to the drawn-window part of the toolkit layer, not to the page.

**Width buttons look like buttons (TL-16, maintainer, 2026-12-22):** the Tools palette's line and border width buttons show only OXTide's LineSize icon and the width with its ▾, with no swatch box, frame, or label under them; the name and width are in the toolTip ("Line width: 5"). The frame stays, wholly see-through (`blendLevel` 100), so a click anywhere on the button opens the menu of widths. Color swatches (FILL, STROKE, BRUSH, PEN) keep their look.
  The Checkbox and Radio Button tool icons lost the dash beside them, so the box and the circle fill their space, as large as the other icons (maintainer, 2026-12-22).
**Only colors have swatch boxes (TL-23, maintainer, 2026-12-23):** in the Tools palette only FILL, STROKE, BRUSH, and PEN keep the round swatch frame and the color box; Draw Filled and the BRUSH #, SPRAY #, and ERASE # shapes show only their picture and label, with the frame wholly see-through so a click still lands (as TL-16).
The shapes and the Draw Filled square are drawn in the window's ink (THM-4): dark on a light window, light on a dark one; the square is filled with the ink while Draw Filled is on and hollow while it is off.
The labels kept under them are in the ink too (decided 2026-12-23: kept rather than moved to the toolTip, so the row still reads at a glance); the colors' labels stay dark, on their light boxes.
The palette draws the swatches again when it opens and when the system's look changes, so a file saved in one look shows right in the other.
**Brush Settings (TL-24, maintainer, 2026-12-23):** an IDE palette (`web/ide/brush.xtstack.html`, `xtShowBrushSettings`) for the brush's shape and the three settings that aren't colors or shapes: `brushHardness` (PNT-25), `brushSpacing` (PNT-26), and `brushOpacity` (PNT-27), each a slider with its number, and a preview of a short stroke painted with them, on paper dark enough to show a light `brushColor`.
It opens from Tools > Brush Settings..., from a double-click on BRUSH # in the Tools palette (a single click still opens the menu of shapes, after 300 ms), and from the Tour's Painting card.
A click on its shape opens the Tools palette's menu of shapes; when the shape changes, the Tools palette tells it (`toolsTellBrush`, `brushShapeChanged`), so nothing polls.
Without the Tools palette it draws a round brush as a circle of its size.
Beside its shape are OXTide's Brush icon and, with the brush's width in pixels, its LineSize icon, in the ink (maintainer, 2026-12-23: "use the OXTide svgIcons in the Brush Settings palette too"); the sliders keep plain labels, as the set has no icon for hardness, spacing, or opacity. The Tour's Brush Settings button shows the Brush icon, which follows the Tour's look.
**Swatches line up (TL-25, maintainer, 2026-12-23):** the Tools palette's swatch rows start where the tool buttons do (8 pixels in), at every width, and each picture is centered in its cell, above the label: the color box with its red slash, the Draw Filled square, a shape, and a width's icon with its number together.
**Label fields (TL-26, maintainer, 2026-12-25):** the Tools palette has a Label Field, before Field: its text is `Label:`, and it is locked, transparent, without a border, and unwrapped, with autoHilite false, as OpenXTalk's label fields are in the stacks read (libDate).
  Its text is aligned right (maintainer, 2026-12-26).
**Starter labels (BTN-20, maintainer, 2026-12-26):** a new button without a name or a label, from the Tools palette or `create button`, starts with one that says what it is: Button, Default, Check Box, Radio Button, Menu, or Popup; option menus, combo boxes, and tabs show their items instead.
  It follows the button's style until the button has a label or a name; a name takes its place, so `create button` and then `set the name of it to "OK"` still shows OK.
  OpenXTalk's own `create button` leaves the label empty (observed); buttons of a scripted kind have none either.
  Once saved and opened again it is a label like any other.
  Fields stay empty, but for the label field; a new svgIcon has its star (SVI-5).
The Inspector's `lockText` checkbox unlocks it.
A List Field from the palette is locked too (LFD-5), and the Align palette's own labels are.

**The screen**

- `the screenRect` is `0,0,<width>,<height>` of the browser window's viewport, and changes when the browser window is resized (a `resizeScreen`-style message is open).
  `the rect of stack` is in screen coordinates, as on the desktop, and is the content area (the card), not counting the frame, as in LiveCode.

**Window frames (default appearance)**

- Each open, visible stack is a window: a frame around its current card.
  The default look is like common Linux desktop windows: a title bar with the stack's title (`the label` or `title`, else its name) centered, window buttons at the right (close, and minimize and maximize when the decorations allow), slightly rounded top corners, a thin border, and a soft shadow; the focused window has a stronger title bar than the others.
- **Light or dark** follows the browser's preference (`prefers-color-scheme`), and later a stack or IDE setting. The frame is drawn with our own CSS: no theme assets are copied (themes such as Adwaita have their own licenses; section 4).
- The card inside keeps its own colors; the frame does not restyle the stack.
- **Resizing (WIN-17, maintainer, 2026-12-05):** a resizable window resizes from its four edges and four corners, each a few pixels wide and reaching a little past the frame, with the system's resize cursors (`ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`).
  A grip drawn in the bottom-right corner shows that it resizes.
  The left and top edges move the window too; the card never gets smaller than 80 by 40 (`resizedRect` in `backend.mjs`).
  As with the title bar, the frame follows the pointer, and the engine gets the new rect on release.
- **`click at` and `drag` (EVT-7, EVT-8, 2026-12-05):** as if the person did them, at card-relative points, as HyperCard stacks use them.
- **Double-clicks (EVT-9, 2026-12-11; maintainer: a double-click on a palette tool places a part):** the page turns a press on the same control within half a second of its click into `mouseDoubleDown`, and its release into `mouseDoubleUp`, in place of `mouseDown` and `mouseUp` (the xTalk sequence `mouseDown`, `mouseUp`, `mouseDoubleDown`, `mouseDoubleUp`; OXT-Beyond's dictionary names the messages, and its `click at` makes no double-click to observe); a third click starts over. One that no handler on the message path takes arrives as a plain `mouseDown` or `mouseUp`, so HyperCard stacks, which have no double messages, lose no click when clicked quickly (a choice of libreXTalk's). `the doubleClickInterval` isn't read yet.
  The engine finds the topmost visible part at a point itself (`part_at`: the card's and background's parts as drawn, inside groups, not the menubar).
  `click at x,y [with keys]` with the browse tool sends `mouseDown` then `mouseUp` to that part or the card, toggling an autoHilite checkbox or radio button first; an unlocked field gets none (EVT-7).
  `drag from a to b [with keys]`: browse, `mouseDown` then `mouseUp`, or `mouseRelease` when the end leaves the part; pointer, the control moves by the distance; a paint tool paints through every pixel on the way (PNT-8), and one not built yet (select, lasso, bucket, ...) only warns (EVT-8).
  Keys named after `with` are held down until the messages' handlers return to the script (the engine's frame depth, as for waits).
- **Mouse buttons (EVT-16, maintainer, 2026-12-16):** the mouse messages carry the button's number, 1, 2 the middle, 3 the right (Control-click on a Mac), so `on mouseDown pButton; if pButton is 3 then popup button "X"` is a context menu; `mouse(3)` asks whether it is down.
  Let go elsewhere, a press ends in `mouseRelease` (EVT-17), unless over a menu it opened; a menu of the system's takes the release, so neither is sent then.
  `mouseMove x, y` goes to the part pressed while a button is down, else to the one under the pointer, the newest place only; `mouseWithin` comes ten times a second (EVT-18); both only if heard (EVT-12).
  A part that a redraw takes from under the mouse gets its `mouseLeave` before the next part's `mouseEnter` (EVT-19, 2026-12-20); they came the other way round, which put out the Tools palette's light.
- **The pointer's place in text, the focus, and grab (EVT-19 to EVT-21, maintainer 2026-12-22: stacks need them to work at all):** EVT-19: each pointer move over a field also tells the engine the character under it (the browser's `caretPositionFromPoint`), for `mouseLine`, `mouseText`, `mouseChunk`, `mouseCharChunk`, and `mouseChar`, described as the click functions describe a click; `clickChar` is the character clicked.
  EVT-20: `the focusedObject`: the page tells the engine as the focus moves (`xt_focus`); `focus` moves it; else the field with the text selection, else the current card.
  EVT-21: `grab <control>` while the button is down (a mouseDown handler) marks the control in the view; the page moves it with the pointer and sets its `topLeft` where it is let go; letting go ends the grab.
  EVT-22 (maintainer, 2026-12-22, found in Safari): a release on a button, graphic, image, or other clickable part sends `mouseUp` when the press began on that part, found again by reference, and the browser's `click` after it is skipped; a hover border drawn between press and release replaces the element, and Safari then sends no `click` at all, so palette buttons needed two clicks there. A `click` with no press (the keyboard) still sends `mouseUp`.
  EVT-22 holds for checkboxes and radio buttons too since 2027-01-02: one pressed while a field was being typed in lost its click to the redraw.
  EVT-25 (2026-12-26): a press in a field while another field's typed text isn't drawn yet redraws the card, and the browser then gave the focus to neither; the field drawn in the pressed one's place takes it on the release, with the caret at the pointer.
  EVT-23 (2026-12-22): `click at x,y` over a field sets `the clickLine`, `clickText`, `clickChunk`, `clickChar`, and `clickCharChunk` as a person's click would, from the engine's own estimate of the layout (lines of `textHeight`, characters half the `textSize` wide, inside the margins, scrolled by `vScroll`, wrapped unless `dontWrap`, as `the formattedHeight` estimates); a list field also chooses the line clicked (LFD-4), with Shift or Command as keys, and gets `mouseDown`, `selectionChanged`, then `mouseUp`. The page's own measure of a person's click is exact; the estimate can differ in proportional fonts.
  EVT-24 (2026-12-24, from MetaCard; found in the maintainer's sprite stack): `flushEvents(type)` is in the standard library and always returns empty, as OXT's Dictionary says; the page keeps events in order and doesn't drop them yet, so clicks and keys that came during a handler still run after it.
  Since 2026-12-26 it does: each click or key waiting carries the time it happened, and the page skips those from before the flush, also ones the browser tells late (`#enqueueEvent` in `screen.mjs`, `Host::flush_events`).
  Since 2027-01-02 that time is counted from the start of the window the event is in: with the main page's start, a click in a stack's own window seemed as old as the time between opening the two, so after a flush (the drum grid's Stop button) its clicks were dropped for that long.
- **A click on a graphic sends `mouseUp` (EVT-10, 2026-12-11):** as on the other parts, so a graphic that is a button's picture (the Tools palette's icons and disclosure triangles, drawn as SVG Icon graphics) does what clicking the button does when its script passes or routes the message.
- **An image part is never dragged by the browser (EVT-11, 2026-12-11):** the page draws an image as an `<img>`, which the browser would start dragging as a picture after a press and a move, cancelling the press; `draggable` is off, so `the mouse` stays down and `the mouseLoc` follows the pointer while a script tracks a drag over an image.
- **Mouse messages nobody hears aren't sent (EVT-12, maintainer, 2026-12-11: no message queue flooded with unneeded or excessive messages):** before the page queues `mouseDown`, `mouseUp`, `mouseStillDown`, `mouseEnter`, `mouseLeave`, `mouseRelease`, a double-click's or the backdrop's, it asks the engine (`Interpreter::heard`, `xt_heard`) whether a handler on the whole message path takes it (front scripts, the part and its owners, part definitions, libraries, back scripts, the standard library), or edit mode does; if not, nothing is queued, run, or redrawn.
  `mouseStillDown`'s timer starts only when something hears it, and skips a tick while the last one runs, so they never pile up.
  Keys, whose default needs to know whether they were passed (EVT-1), drags and drops, and a field's messages are always sent.
- **The Tools palette reflows and stays on screen (2026-12-11, maintainer):** dragging its lower right corner sets how many columns of tools it has, 1 to 6, from the new width (`resizeStack`); a palette taller than the working screen takes more columns until it fits; and after a move, a resize, or a section opened or closed, its top, title bar included (`the effective rect`), stays below the top of the working screen (`toolsKeepOnScreen`).
  Up to 10 columns since 2026-12-25 (TL-27, maintainer: almost a flat toolbar), or as many as the screen has room for; the palette's `minWidth` and `maxWidth` are one column and the most columns, so the window stops there.
- **`go stack "x" in [a] new window` (GO-4, maintainer, 2026-12-05):** as HyperCard stacks write it; every stack already has its own window and `go stack` leaves the others open (WIN-1), so it means the same as `go stack "x"`.
- **HyperCard's palettes (WIN-18, maintainer, 2026-12-05):** `show` and `hide` of the `scroll window`, `tool window` (`tools`), `pattern window` (`patterns`), `fatbits`, `message watcher`, and `variable watcher`, optionally `the` before and `at x,y` after, compile and do nothing but hand the host a warning, so the rest of a script compiles and runs.
  No scroll palette will be built: the maintainer plans a navigator for moving around stack windows across screens instead.
  The message box is not one of them: it is to be its own stack window, a palette, on the web page's stand-in screen and in desktop builds, as in HyperCard and the Community Engine (maintainer, 2026-12-05; next step), and `show`/`hide message box` will act on it.
- **The message box (MSG-1 to MSG-3, maintainer, 2026-12-05):** its own stack window, a palette, wherever one can be shown: on the web page's stand-in screen (in place of the page's "Message box" panel) and in desktop builds, as in HyperCard and the Community Engine.
  The stack is our own, written in xTalk in the standard library (not MetaCard's, not drawn by the host): a command field, whose line Return runs with `do`, and a results field; its name won't start with `rev`.
  **Built (step 1):** `msg`, `message box`, `message window`, `msg box`, `msg window`, `the message`, and `the msg` name one container the engine keeps, the last value `put` showed (MSG-1); `put x into|before|after` it shows the value as a plain `put` does; a bare `message` names it only as a `put` target, since scripts name parameters `message` (MSG-2).
  **Built (MSG-3, 2026-12-05):** the library's `msgbox.xt` makes a palette stack "Message Box" the first time it's needed, a short strip along the bottom of the screen as HyperCard's was, with a one-line Command field and a one-line locked Results field, without changing the current stack and with messages locked meanwhile.
  Where the host shows windows, every `put` with no container also sends `messageBoxShowValue` through the current card's path; the library puts the value in Results, replacing what was there, and shows the stack, as HyperCard's message box did.
  `show msg [at x,y]` and `hide msg` (any name for the message box) send `showMessageBox` and `hideMessageBox`; a stack may handle any of these to change its message box.
  Return in the Command field runs its line with `do` in the front stack that isn't a palette; Return elsewhere passes on.
  Where no windows are shown (`xt`), `put` goes to the terminal and no stack is made unless a script shows it.
  **The page's Console (maintainer, 2026-12-05):** the page's old "Message box" panel is now the Console: the page's notes, script and compile errors, engine warnings (WRN-1), exceptions the page didn't catch, and the engine stopping (WEB-1); `put` output goes only to the palette (the page keeps a list of it, `xtUi.puts`, for tests).
  A standalone page has no Console panel: those lines go to the browser's console.
  Later the Console may become a tab of the message box, so desktop builds show it too.
  **Tabs (MSG-4, maintainer, 2026-12-05):** Message (the Command line) and Script (several lines and a Run button), as tab buttons along the top; the one shown is hilited, and the palette grows for the Script tab, whose Results field holds several lines.
  **Switching tabs (MSG-11, maintainer, 2026-12-12):** the palette keeps its top left corner and grows or shrinks downward, so its title bar stays where the person put it; only where its bottom would go past the working screenRect does it move up, as far as it went past (`messageBoxAboveScreenBottom`), and never above that area's top (MSG-9). (Until 2026-12-12 it kept its bottom edge and grew upward.)
  Both run with `messageBoxRun`: `do` in the front stack that isn't a palette, so lines reach that card's handlers; as in HyperCard and LiveCode they can't define handlers.
  The Script tab replaced the page's Script area and its Run button (the lXT Web IDE, maintainer, 2026-12-05); its sample script is the Tour's last card.
  **Resizing (MSG-5, maintainer, 2026-12-05):** the palette is resizable, and its fields follow its right and bottom edges through the geometry library (GEO-1): `messageBoxStick` writes each control's `cREVGeometry`, and `messageBoxTab` sets them per tab (in the Message tab only widths change); the Script tab's height is kept when leaving it (`uScriptHeight`).
  The library keeps one handler per name, so the message box has no `resizeStack` of its own: it would replace the geometry library's.
  **The Message tab's fields (MSG-6, maintainer, 2026-12-05):** Command is one line with no scrollbars (`hScrollbar` and `vScrollbar` false; a long line scrolls with the caret); Results holds every line of what was put, with a vertical scrollbar, and stretches with the window, so the Message tab is resizable up and down too (150 high at first, at least 100, its height kept in `uMessageHeight` as the Script tab's is in `uScriptHeight`).
  **Closed and opened again (MSG-7, maintainer, 2026-12-05):** closing the palette with its close box keeps its stack, closed; a `put` (`messageBoxShowValue`) and `show message box` open it again as a palette (`messageBoxReopen`), keeping the current stack, and the global Tools menu has Message Box, which does the same.
  **The Script tab's divider (MSG-8, maintainer, 2026-12-05):** a bar between Run and the results (graphic "Divider", only in the Script tab) moves the line between the script and its results as it is dragged (`mouseStillDown` and `the mouseV`, `messageBoxDivide`); the results' room is kept in `uResultsSpace` (at least 40, leaving the script some room), and as the window is resized the script stretches while the results keep their room (`messageBoxLayoutScript`).
  The divider shows as a 1-point line (graphic "Divider Line", `#8080806b`, a see-through gray quiet on light and dark windows) in the middle of the 6-point bar that takes the drag, which has no fill (maintainer, 2026-12-12: the solid light bar stood out too much).
  **On the screen (MSG-9, 2026-12-05):** a tab grows the window upward from its bottom edge, which once pushed the Script tab's title bar above the page's screen, out of reach (the maintainer); now its top, title bar included (`the effective rect`), always stays below the top of `the working screenRect` (or `the screenRect` where the host gives no working one), so the system's own menu bar, Dock, or taskbar never hides it on desktop builds (maintainer, 2026-12-05): a tab that grows the window stops there and the window is shorter, or moves down when that leaves less than the tab's minimum (`messageBoxOnScreen`); making it places it above the Dock; and `show message box`, Tools > Message Box, and a `put` bring a window whose top went above back (`messageBoxKeepOnScreen`).
  **History (MSG-10, maintainer, 2026-12-09):** Up and Down in the Command line go through the lines run there, as the page's old Script area did: up shows the one before (past what was just run), down the one after, and past the newest what was being typed; at most 50, the same line twice in a row kept once (`messageBoxRemember`, `messageBoxRecall` in `stdlib/msgbox.xt`, through `arrowKey`, KEY-5).
  For now it lasts while the page is open, in the Message Box stack's `uHistory`; keeping it between visits waits for a place where the IDE keeps its own files.
  **Next:** Pending Messages (the queue, refreshed while shown, with Cancel); later front and back scripts, stacks in use, global variables and properties, and the Console; then command history and saved position.
- **Size limits (WIN-20, maintainer, 2026-12-05):** `minWidth`, `minHeight`, `maxWidth`, and `maxHeight` of a stack, with LiveCode's names, limit only what the person does by dragging a window's edges (`resize_stack`); the side dragged gives way, and a larger minimum than maximum lets the maximum win.
  Scripts set any rect, even 0 by 0, still visible, as in HyperCard and LiveCode (maintainer).
- **Live resizing (WIN-21, maintainer, 2026-12-05):** while the person drags a window's edge, the page tells the engine each new size as soon as the one before is done, so `resizeStack` (and the geometry library) lays the card out during the drag, not only on release.
  Each resize draws the screen again, so the drag follows the pointer on the page and draws on the frame shown now.
- **The IDE's stacks stay reachable (WIN-22, maintainer, 2026-12-05):** the stacks that come with the IDE (the Message Box, the Tools palette) keep their title bars below the top of the working screenRect (the screenRect where the host gives none), so the system's menu bar, Dock, or taskbar never hides them: `stdlib/ide.xt` (`xtKeepOnScreen`, `xtBelowScreenTop`, `xtScreenArea`) moves them back, keeping their height unless given a least height.
  People may do what they want with their own stacks' windows (the maintainer: a user-centric ethos); any stack only opens below that top (WIN-41).
  The defaults, 0 and 65535, are no limit (assumed; LiveCode's own defaults weren't checked); the page keeps its floor of 80 by 40 (WIN-17) for taking hold of a window, and the view gives each window its limits so the drag outline stops at them.
  The Message Box sets them per tab: 240 wide at least; the Message tab keeps its height, and the Script tab is at least 180 high.
- **The topStack (WIN-19, 2026-12-05):** the front open stack that isn't a palette, as LiveCode's dictionary describes it (the front window of the lowest mode); with only palettes open, the front one.
  The page's main view shows its card, and its window is the one marked `top` in the view's window list (for visual effects and the native app), so a palette such as the message box in front doesn't replace it.
  Events still go to the window they happened in.

**Modes (LiveCode's stack modes, as remembered; check OXT's docs)**

| Mode | How it behaves |
|---|---|
| toplevel (editable) | an ordinary window |
| modeless | an ordinary window that is not for editing |
| palette | a small utility window with a slim title bar, always above ordinary windows |
| modal | in front of everything; the rest of the screen is dimmed and does not take clicks until it closes; the script that opened it waits (the waiting status, 5.5, fits this) |
| sheet | a modal window attached to its parent window, sliding down from the parent's title bar |
| pulldown, popup, option | shown as a menu: no frame, in front, closed by a choice or a press elsewhere; the script that opened it waits (MNU-28) |
| drawer | later |

Commands as in LiveCode: `go stack "x" as modal`, `modal stack "x"`, `modeless stack "x"`, `palette stack "x"`, `topLevel stack "x"`, `sheet stack "x"`; `the mode of stack`.

**Decorations**

- `the decorations of stack` lists what the frame shows: `title`, `close`, `minimize`, `maximize`, `menu`, or `default`; empty means no frame at all (a borderless window). `the resizable of stack` adds resize handles at the edges and corners. Exact words and defaults: check OXT's docs.

**Behaviour**

- Dragging the title bar moves the window and sets `the rect` (and `the loc`) of the stack; the engine gets `moveStack`.
  Resizing sets the rect and sends `resizeStack`.
  Clicking a window brings it to the front and makes it `the topStack`; the one behind gets `suspendStack`, the front one `resumeStack`.
  The close button sends `closeStackRequest` (a handler can refuse) and then `closeStack`.
  Minimize sends `iconifyStack` and moves the window to a strip along the bottom of the screen (our own "taskbar"); clicking it there sends `unIconifyStack`.
  Maximize fills the screen; again restores.
  Message names are LiveCode's as remembered.
- Several stacks are shown at once, each in its own window, in front-to-back order. The engine needs `the openStacks` and `the topStack`, and the view (BKD-3) grows into a list of windows, each with its stack, mode, rect, decorations, and current card.
- Accessibility: each window is a labelled region (ARIA `dialog` for modal and sheet), the title bar can be focused, and windows can be moved and closed with the keyboard.
- Native backends (macOS, Windows, Linux toolkits) let the operating system's window manager do all of this; the engine's modes, decorations, and messages stay the same, so a stack behaves alike everywhere.

**Built (2026-11-28), the first step:**

- Engine: the open stacks, front to back (`World::open`; `the openStacks` gives their names, `the topStack` the front one's reference) (WIN-1; a palette in front doesn't count, WIN-19); each stack remembers the card it shows, so `go stack` returns to it, and every change of current card goes through `World::show`; modes `toplevel`, `modeless`, `palette`, `modal` with `toplevel|modeless|palette|modal stack ...` and `go stack ... as <mode>`, and `the mode of stack` (read-only; not saved in stack files; since 2026-12-17 OpenXTalk's number, as its Dictionary lists them: 0 closed, 1 editable, 2 cantModify, 3 modeless, 4 palette, 5 modal, 6 sheet, 7 to 9 menus; the page still gets the word) (WIN-2); `close stack ...` closes the window, keeps the stack in memory, and sends `closeStack` (WIN-3); `the screenRect` from `Host::screen_rect` (empty under `xt`) (WIN-4); for a window manager, `Interpreter::focus_stack` (sends `suspendStack` to the old front stack, then `resumeStack`), `move_stack` (sets the rect, sends `moveStack`), and `close_stack` (WIN-5); the view's `windows`: open stacks back to front with `ref`, `mode`, `title` (label, else name), `rect`, `top`, `visible`, `card`, `parts` (WIN-6).
- `the screenPixelScales`, one device-pixel scale a screen in the order of the screenRects, and `the screenPixelScale`, the main screen's (WIN-31, 2026-12-09): from the host's `screen_pixel_scales`, by default 1 a screen and so empty with none; the page gives `devicePixelRatio`, the native app each screen's (AppKit `backingScaleFactor`, GDK and tao monitor scales).
- A stack's `scaleFactor` (WIN-32, 2026-12-09, maintainer; observed in OpenXTalk Beyond the same day): 1 by default, a number above 0 or empty for 1, else an error; the rect stays in the stack's units; the page draws the card with CSS `zoom` from its top left, so the frame grows with it, and divides pointer distances by it (`cardPoint`, edit-mode drags, window resizing, maximize).
- A card's `scaleFactor` (WIN-33, 2026-12-09, maintainer: the same name as the stack's; zoom inside the window chosen over resizing it): the same rules; the window keeps its size, and the page draws the card at both scales inside a scrolling `.xt-surface` viewport the size of the window's content; pointer distances are divided by both.
- **The windowBoundingRect (WIN-34, 2026-12-10, from MetaCard and LiveCode; needed by MetaCard's IDE):** the main screen's working area (line 1 of `the working screenRects`), or the rectangle a script set (four numbers, rounded; empty goes back); empty with no screen. Only reported: windows aren't yet kept inside a rectangle a script set.
- **Nothing a person makes lands in a palette (WIN-40, maintainer's report, 2026-12-19):** a menu item runs with the topStack as the default stack, as an event does (a palette's own menu with the palette); before, opening the Tools palette left it the default, so Paste put things in it. With only palettes open, Paste, Duplicate, and a double-clicked tool make nothing.
  Scripts can still build in a palette, and one opened as an ordinary window can be edited.
- **The Windows menu (WIN-35, maintainer, 2026-12-10):** the web IDE's menubar has a Windows menu: Gather All Windows, then a person's own windows, front to back, then the IDE's own (the Message Box, the Tools palette, the Dictionary, known by name: `xtIdeStack`) after a separator of their own when any is open; hidden stacks are left out, minimized ones listed, the front window checked, a name's `&` doubled (`xtWindowMenu`, `xtShownWindows` in `stdlib/ide.xt`).
  Choosing a window brings it to the front, restoring it first if minimized (`xtShowWindow`).
- **Gather All Windows (WIN-36, maintainer, 2026-12-10):** every window shown, the IDE's included, keeps its size and its order front to back and moves so its outer top left is 8 pixels inside the working screenRect's top left, plus 24 pixels down and right a window from the backmost: the title bars step diagonally, the front one last (`xtGatherWindows`); palettes and modal dialogs, which float above, take the last steps, so they cover no other title bar.
  A window whose title bar would pass the screen's bottom starts a new run at the top; minimized and hidden windows stay; with no screen the top left is 0,0.
- **The backdrop (BDR-1, 2026-12-10, from MetaCard and LiveCode; maintainer: an optional borderless window that always stays behind the program's other windows, covering what is behind them for a presentation or a kiosk):** a backdrop that isn't `none` (SET-5) is in the view as `backdrop`, "r,g,b"; the page draws `.xt-backdrop` over its whole screen, under every window, and a click on it sends `mouseDownInBackdrop` and `mouseUpInBackdrop` (the mouse button) to the current card. A pattern's number or image id isn't drawn yet: it shows as black.
- **The hideBackdrop (BDR-2, 2026-12-10, from MetaCard and LiveCode):** a setting (SET-5, false by default, as observed in OpenXTalk Beyond); when true, the view has `hideBackdrop`, and the page hides the backdrop while its window has no focus (the Screen marks the page `xt-away` on the window's `blur`, and clears it on `focus`).
- **The backdrop's own window (BDR-3, 2026-12-11, maintainer: "a 'backDrop' window for presentations which always stays behind all other stack windows"):** in a native app that makes the stacks' windows (macOS), the backdrop is a frameless system window covering the main screen below the menu bar, kept behind every other window by the app; the hideBackdrop hides it while another program is in front (`docs/design/native-windows.md`).
  WebAssembly exports `xt_screen(width, height)` and `xt_window` (JSON `{action: focus|move|close, ref, rect}`).
- Page (`web/backend.mjs`, `describeWindows` and `renderScreen`): the Screen panel is the screen; each open stack is a window: a frame around its card (the stack's rect is the card area), a Linux-style title bar with the title centered and a round close button, light or dark with the browser, a slim title bar for palettes.
  Drag the title bar to move (the engine gets the new rect and `moveStack`), click a window to bring it to the front, close with the button.
  Palettes stay above ordinary windows; a modal window is above everything, with the rest dimmed and inert.
  The page reports the Screen panel's size to the engine on load and on resize.
  Windows are plain `<div>`s with ARIA roles (`region`, or `dialog` with `aria-modal` for modal), so page styles do not leak in.
  Checked with headless Chrome screenshots in dark and light.
- **Built (2026-11-28), step 2:**
  `the decorations of stack` (WIN-7, saved with the stack): `default` by mode (ordinary windows: title, minimize, maximize, close; palettes: title, close; modal: title), empty for no frame, or a list of `title`, `close`, `minimize`, `maximize`.
  `the iconic of stack` (WIN-8, not saved) and `Interpreter::iconify_stack` (sends `iconifyStack`, or `unIconifyStack` and brings the window to the front); minimized windows wait in a taskbar along the bottom of the screen.
  `Interpreter::resize_stack` (WIN-10) sets the rect and sends `resizeStack newWidth, newHeight, oldWidth, oldHeight`; a resizable stack (`the resizable`, not modal) has a grip in its bottom-right corner.
  Maximize fills the screen and the same button, or a double-click on the title bar, goes back (the page remembers the earlier rect).
  **Opening and closing (WIN-12, built 2026-12-03, order as observed in OpenXTalk Beyond):** a stack that opens sends `preOpenStack`, `preOpenCard`, `openStack`, `openCard`; another card of an open stack, `closeCard`, `preOpenCard`, `openCard`; closing, `closeCard`, `closeStack`; all to the card.
  A stack that only comes to the front gets none.
  **The program starting (STU-1, 2026-12-10, as in LiveCode and MetaCard; maintainer: needed by standalones and for building an IDE):** a host calls `Interpreter::start_up` (wasm `startUp`) as the program starts; the next stack opened then sends `startup` to the card it opens on before `preOpenStack`, and stacks opened later never do. Standalones (`player.html`) call it before opening their stack; `xt run` opens a stack file (known by its contents, `xt_stackfile::is_stack`) as the first stack. The test page doesn't: its stacks are opened by the person.
  **Backgrounds (WIN-13, built 2026-12-03, order as observed):** when the background changes, `closeBackground` after `closeCard`, `preOpenBackground` before `preOpenCard`, and `openBackground` before `openCard`, each with the background's id, to the card.
  Every libreXTalk card has a background, so an empty one sends them too, as in HyperCard; in LiveCode only groups with `backgroundBehavior` do.
  Not yet: `suspendStack` and `resumeStack` when a script (not the person) changes the front stack.
  **`closeStackRequest`** (WIN-9): the close button sends it first; if a handler takes it and does not `pass` it, the window stays open; once the queued handlers finish, the engine closes the window when the message was passed off the end of the path (it records the last message a `pass` sent past the end) or nobody handled it.
  The `close stack` command still closes directly.
  Window actions `resize`, `minimize`, `restore` join `focus`, `move`, `close`.
- **Built (2026-11-28): the opener of a modal stack waits (WIN-11).**
  `modal stack "x"` (and `go stack "x" as modal`) parks the script until that stack closes or stops being modal, when the host shows windows (`Host::shows_windows`; the web host does; under `xt` nothing could close it, so the script goes on as before).
  The VM's waits are now a stack, each with the frame depth it began at, and a wait is checked only when the frames are back at that depth; so while the opener is parked, the modal stack's own handlers run above it, and their dialogs nest their own waits.
  Events (clicks, menus, window actions) are taken while the only thing running is a parked opener (`Interpreter::is_waiting_for_modal`); starting a new script is not.
  The WebAssembly `run` answers `modal` then, and `XtEngine.runScript` resolves with `"modal"`; the page says it is waiting for the modal window.
- **Not yet:** sheets, drawers, `systemWindow`, and the layers between modes (designed in `docs/design/window-modes.md`, WIN-23 to WIN-29, 2026-12-09; the page plays the window manager, WIN-29, defined by freedesktop.org EWMH 1.5, the primary reference for window behavior, with OpenStep and the Toolbox as secondary); resizing from edges; keyboard moving of windows.
- **Planned (maintainer, 2026-11-29): selection in edit mode.**
  When the person edits a stack (the authoring tools, not built), a selected object shows a temporary dotted border, "marching ants", while it is selected or being resized, with handles for resizing.
  The backend draws it as an overlay, never as a property of the object, so it is not saved, and it does not change the object's own border (BKD-4: a group shows an edge only with showBorder, PRT-18).

**Suggested first step (done, above):** a frame around every open stack (title, close button, drag to move, the topStack on click, light and dark), the `toplevel`, `modeless`, `palette`, and `modal` modes, `the screenRect`, and the messages above; then decorations, resizing, minimize and maximize, and sheets.

**Where a stack with no place opens (WIN-38, field note FN-1, maintainer 2026-12-14, built 2026-12-16):** a stack just created, or opened from a file that holds no rect, has its center put at the main screen's working center; if it doesn't fit in the working screen, its top left goes at the working screen's top left instead.
It is placed before the script's next statement, so a script's own `set the rect` or `set the loc` right after still decides; a stack saved with a rect opens where it was; with no screen (`xt`), nothing moves.
- IDE-19 (maintainer, 2026-12-20): File > Show Warnings, checked while on, on at first, kept in the page's storage (`xtShowWarnings`): whether the Console shows warnings (WRN-1); errors always show.
- WIN-41 (maintainer, 2026-12-20): in the IDE only (a standalone's windows open where it puts them), a stack that just opened, the IDE's or any other, never has its window's top (title bar included) above the top of the working screenRect of the screen it is on: the page moves it down, the same size, after its opening handlers and before its first drawing, without `moveStack`, and warns the host with both rects (WRN-1), as `xtKeepOnScreen` does for the IDE's stacks (through `xtWarn`, which only the standard library can call). Once open, scripts and people may put it anywhere; menus are left out.
- WIN-42 (maintainer, 2026-12-22: palette buttons were slow to respond): a click on a window that isn't in front brings it forward once the press is over, not at the press, so the redraw doesn't replace the part pressed and a field clicked keeps the focus.
- WIN-43 (maintainer, 2026-12-22): when only separate parts on cards changed (a button's border shown while the mouse is on it), the page draws only those parts again, not every window; a part selected for editing, one in a group, and anything else changed still redraw all.
- WIN-44 (maintainer, 2026-12-22): the Window Manager's screens and stand-ins are made with a one-pixel, flat outline and no border (`msThinEdge`), whatever line width, border, or bevel the Tools palette has put in the templateGraphic; before, they took the palette's widths and came out too thick, too thin, or beveled.
- WIN-45 (maintainer asked, 2026-12-24; from MetaCard, as OXT-Beyond 9.7.1's Dictionary gives it): `the destroyStack` and `the destroyWindow` of a stack, false by default.
  When a stack closes and a stack of its file (the mainstack or a substack) has destroyStack true, the mainstack and its substacks are removed from memory once none is open and no handler is running; a stack opened again before then stays (OXT's Dictionary says it is closed and removed after the handler; not checked, so libreXTalk keeps it), and so does a file whose stacks are the only ones in memory.
  No message is sent for the removal; the file the stack came from isn't touched.
  destroyWindow is kept, with no effect.
- WIN-46 (2026-12-24, as in MetaCard's File menu): the IDE's File menu has Close Stack, which closes the front stack (not a palette), and Close and Remove from Memory, which closes the front stack's mainstack and substacks and deletes them from memory; when the IDE warns about unsaved stacks and one of them has changes, it asks first.
- WIN-47 (2026-12-25, observed in OXT-Beyond 9.7.1, though its Dictionary lacks it): `the topWindow` is another name for `the topStack`.
- WIN-49 (2026-12-26, observed in OXT-Beyond 9.7.1): a stack's `closeBox`, `minimizeBox` (`collapseBox`), and `maximizeBox` (`zoomBox`) are true while its decorations hold that part, and setting one changes them; `default` counts as `title,menu,minimize,maximize,close`, as OXT writes it out. OXT-Beyond's minimizeBox stayed true whatever the decorations; ours follows them, as its Dictionary says.
- WIN-50 (2026-12-26, as OpenXTalk's Dictionary describes it): `set the fullscreen of stack` to true covers the whole screen, with no frame, though `the decorations` stay as they were; false puts back the rect it had.
  While it is true, setting the stack's size or place does nothing, and saving keeps the rect it goes back to; the fullscreen itself isn't saved.
  In a browser, and in the IDE with every stack in one window, the screen is the page.
- WIN-51 (2026-12-26, same source; values read back as observed in OXT-Beyond 9.7.1): `the fullscreenMode` is empty (the stack becomes the screen's size, less a menubar drawn in it, and gets `resizeStack`, also when the screen changes), `exactFit`, `letterbox`, `noBorder`, `noScale`, or `showAll`; anything else is an error.
  The scaled modes leave the stack's rect alone and draw its card larger or smaller; around it is black, or with `showAll` the card's color and the parts outside the card.
- WIN-52 (maintainer, 2026-12-26; ours): Escape leaves fullscreen when no script handles `escapeKey`, or one passes it. A handler that doesn't pass it keeps the stack fullscreen; a modal stack in front keeps Escape for itself.
- WIN-53 (2026-12-26): in a native app a fullscreen stack covers the real screen it is on, menu bar and Dock too, whether it has a window of its own (macOS) or the app's (a standalone, on every system).
  On macOS it isn't a space of its own: it is at the ordinary window level, so palettes, modal stacks, `answer`, and `ask` stay in front, and the menu bar comes when the pointer is at the top.
  In the IDE with a window for each stack on Linux and Windows, where the web view makes the windows, only the stack's window changes size.
- WIN-54 (2026-12-26, from LiveCode's Dictionary): `the systemWindow` of a stack is `system` among its decorations; it is drawn as a palette in front of the others, and in the Mac app floats above other programs (`floats` in `stackWindow`), where OXT does nothing on macOS. Not yet: Windows and Linux.
- WIN-55 (2026-12-26, same source): `the windowShape` is an image's id; the view carries its picture (`shape`), and the page masks the card with it and draws no frame. Not yet: clicks passing through what is cut out, and the Mac app's separate windows, which need a see-through system window.
- WIN-56 (2026-12-26, same source): `the liveResizing` is kept and changes nothing, as in OXT.
- **WIN-57 (2027-01-01):** `the hidePalettes` (false): palettes hidden while another program is in front; until it is set, the Mac app hides them as before; false keeps them over other programs.
- **WIN-58 (2027-01-01):** `the raiseWindows` is kept and does nothing yet.
- **WIN-59 (2027-01-01):** `controlAtLoc` names a part inside a scripted kind, as a step in a grid's row, `control id <n>`, since those have no number (PRT-2); OXT counts them.
- WIN-39 (2026-12-17): `controlAtLoc(point)` and `controlAtScreenLoc(point)` give `control <n>` (n among all the card's controls in layer order, groups included) for the topmost, innermost control there, empty where none, as OXT-Beyond answers; `controlAtScreenLoc` looks through the open windows front to back and adds `of stack "<name>"` when the window isn't the current stack (OXT's Dictionary gives no stack; a reference that works is kept). `globalLoc` and `localLoc` turn window points into screen points and back, by the current stack's rect.
