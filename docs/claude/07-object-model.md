## 8. The object model (summary of the Part Prototype Table)

> **Direction change, mostly built.** The kinds' properties below come from the standard library's `stdlib/parts.xt` (`part ... end part`, PRT-10, 5.10); the kind words themselves are still engine-level. The standard set will also gain a generic `part` kind (synonyms `widget` and `control`) and resource kinds (`file`, `url`, `audioClip`, `videoClip`), see 5.13.

- **Kinds**: stack, background, card, group, button, field, scrollbar, image, graphic, the generic `part`, and the resource kinds `audioClip` and `videoClip`.
  A stack holds backgrounds, cards, and clips; a card uses one background; cards, backgrounds, and groups hold groups and controls.
  Planned: `player` and `browser` (5.19).
- **Generic `part`** (`widget` and `control` are synonyms): a reference of kind `part` matches any control (group, button, field, scrollbar, image, graphic, or a plain part), so `part 2` is the second control of the card in creation order and `the number of controls` counts them all.
  The object found keeps its own kind: `put part 1` gives `button id 4`.
  `create part` makes a plain part with a rect.
  Provisional rule ID OBJ-13 (check against the spec document).
- **Clips**: `create audioClip "beep"` and `create videoClip` make a clip in the current stack (or `in stack ...`).
  Clips have no rect and are not drawn; their message path is the clip, then the stack.
  Properties so far: `loudness` (audio, 100), `frameRate` (0) and `scale` (1) (video); the clip data waits for stack files.
  Provisional rule ID OBJ-14.
- **Ids are numbered per stack (OBJ-15, built 2026-11-27).**
  A stack's own id is unique in the whole engine; every other object has an id unique within its stack, counting from 1 (a new stack's background is 1, its card 2), never reused, and kept when the stack is saved and opened again.
  A reference names the stack: `button id 3 of stack id 1` (OBJ-16); the short `button id 3` means the current stack, and `button id 3 of stack "Demo"` looks in that stack.
  Every object also has a **number** (position among same-kind siblings, in creation order, which is also front-to-back order); an optional **name** (not unique; first match wins, case-insensitive).
  A reference as a value is the text `button id 12 of stack id 1`.
  A **field** in a value position gives its text, and in an object position (after `of`, `to`, `me`) it gives the reference.
  A field is a **container** (can be put into, chunked, `add`ed to, `delete`d from).
  No other kind is.
- A new engine starts with one stack named Untitled, one background, one card. `create stack` and `create card` make the new one current.
- **Properties**: common `name`, `id`, `number`, `owner` (read-only), `script`.
  Parts with a rect have `rect`, `left`, `top`, `right`, `bottom`, `width`, `height`, `loc` (setting an edge moves the part; setting width/height resizes it keeping the top left).
  Per-kind defaults are in `objects.rs` and the Part Prototype Table.
  Boolean properties accept only `true`/`false`.
  Reading an unset property gives empty text; setting an unknown property creates a custom property.
- **LiveCode forms from real stacks (2026-11-29):** a bare word names an object, `stack revTools` (a variable's value, or the word itself) (OBJ-19); `there is a|no <object>` (OBJ-20); `answer warning|information|question|error ...` reads the icon word and sets it aside (DLG-5); `answer file ... with type "JSON Files|json|JSON"`, repeatable, taking the extensions from the middle field (DLG-4); `set ... to a, b, c` joins a comma list, as `put a, b`, `get a, b` (2026-12-10, maintainer), and `return a, b` do (SET-1); a bare `repeat` repeats forever (CTL-11); `len` is `length` (FN-1).
  Imported widgets keep `widgetKind` and `widgetState` (OXT-7); the page draws a 50% gray box where one would be (OXT-13).
  **Widget stand-ins (2026-12-05, PRT-13, WID-1 to WID-3, `docs/design/widget-stand-ins.md`):** a part definition whose `widgetKind` default names a LiveCode widget kind stands in for it; opening a stack makes those widgets its instances and sends `OnLoad pState` (`stand_in_widgets`, `send_to_definition`); `create` sends `OnCreate`; engine-sent handlers put `the result` back (`Frame::result_before`). Definitions get setProp and getProp for built-in properties (`prop_handler`, `definition_handler`). The first stand-in is `svgIcon` in `stdlib/parts.xt`. Text references read scripted kinds' names (`World::ref_kind`), so an instance's long id works as a reference.
  `the loadedExtensions` and other LiveCode Builder syntax come later (maintainer, 2026-12-03).
- **More LiveCode forms from the collection survey (2026-11-29):**
  `set` without `the` (`set lockCursor to true`) (SET-2); `itemDel` for `itemDelimiter` (PRP-9); `the cursor` and `the lockCursor`, remembered only (SET-3); `exit to MetaCard|Revolution|LiveCode` (CTL-12); `then` on the line after `if` (CTL-13); empty arguments `f(,,x)` (HND-14); comma lists in `put` and `return`; `grp` and `img`; an object named by a `the` expression; `the selectedText|selectedChunk|selectedLine of field x` (SEL-4); `create widget ["x"] as "kind" [in group "g"]` (OXT-9; the name optional and `as` before or after `in`, making the kind's stand-in when it has one, WID-3, 2026-12-09); `dispatch [function] msg [to obj] [with a, b]`, putting handled or unhandled in `it` (DSP-1).
- **Template objects (TPL-1 to TPL-3, 2026-12-09, from MetaCard, LiveCode, and OpenXTalk; maintainer: one for each built-in kind):** `the templateStack`, `templateBackground`, `templateCard`, `templateGroup`, `templateButton`, `templateField`, `templateScrollbar`, `templateGraphic`, `templateImage`, `templateAudioClip`, `templateVideoClip` (TPL-1): objects in no stack, made when first named, named as written in every form; `reset the templateX` puts one back to the kind's defaults (TPL-2; any other `reset` is a handler's); `create` gives a new object every property its template set that differs from the kind's default, and the script, but not the name (TPL-3). Kinds written in xTalk (player, browser, svgIcon) have none yet.
- **Paint settings (PNT-4, 2026-12-10, from HyperCard, MetaCard, and OpenXTalk; needed by the maintainer's tools palette):** `the brush`, `brushColor`, `penColor`, `lineSize`, `eraser`, `spray`, `filled`, `polySides`, `roundRadius`, `centered`, `multiple`, `brushPattern`, `penPattern` are global settings with OpenXTalk's defaults (observed 2026-12-09), checked when set (the brush, eraser, and spray are a built-in brush, 1 to 35, or an image's id, as OpenXTalk says "can't find image"); with `of`, `lineSize` and the rest are an object's own. Remembered until the paint tools use them. `the loadedExtensions` lists the identifiers of kinds declared with `kind` (PRT-14).
- **The IDE's settings (SET-5, 2026-12-10, from MetaCard and LiveCode; maintainer: needed by MetaCard's IDE, which sets them from its preferences):** `the lookAndFeel` (Appearance Manager, Macintosh, Motif, Windows 95, kept as written), `emacsKeyBindings`, `pointerFocus`, `raiseMenus`, `raisePalettes`, `systemFileSelector`, `selectionHandleColor`, `showInvisibles`, `backdrop` (none, a color, or a pattern), `stackFileVersion` (2.4 to 8.1), `explicitVariables`, `preserveVariables`: global settings in the same table as the paint settings, with the Dictionary's defaults where it gives one, else OpenXTalk Beyond's (observed 2026-12-10); checked when set, remembered, not acted on, apart from the backdrop, which is drawn (BDR-1). Error messages name a setting as it is written (`lookAndFeel`). `explicitVariables` waits on strict and lenient modes.
  Across about 300 real stacks, scripts that don't compile went from 679 to 398.
  Then: `is [not] within <rect>` (OPR-4); `f (x)` with a space before the parenthesis, outside space-style arguments (HND-15); `on` as a preposition (`the number of buttons on this card`) (CHK-11); a known property or function without `the` (`loc of me`, `number of words of x`) (EXP-7); `cd fld` and `bg btn` (OBJ-21); `ask password [clear]` (DLG-6).
  Down to 287.
  Then: `the p["k"] of obj`, read and set, for array custom properties (PRP-10); `there is a file|folder x`, through `Host::path_exists` (`xt` checks the disk; a page knows none) (URL-4); `grc`; `(a, b)` as one value; dotted names such as `Lib.greet` (LEX-12); `go invisible|visible` (GO-2); `and` between `answer` buttons and `as sheet` (DLG-7).
  Down to 240.
  Then (survey of 345 files, 632 scripts failing to 557): `@pVar` reference parameters, copied in and back out when the handler returns (HND-16); `setHome -100,50`, a negative first argument (HND-17); `try` without `catch`, and `finally` (CTL-14, Provisional: `exit`, `return`, or an error in the catch skip `finally`); `repeat with ... step n` (CTL-15); negative chunk numbers, `line -1` the last (CHK-12); `create invisible` (OBJ-22); `delete global|local` (ARR-3); `select before|after <field>`; HyperCard's `type <text> [with <keys>]`, into the selection, unless the script defines `on type` (SEL-7, 2026-12-02); `focus [on] <field>|nothing` (SEL-5; no keyboard focus kept for other kinds); `the fontNames` in the standard library, from the host or a generic list (FNT-1).
  Then 557 to 501: `the (expression)` (EXP-8); `the enabled grp "x"`, a property with its object and no `of` (EXP-9); `do tJS in widget "x"` with no `as` (JS-2); `show|hide ... with [visual effect] ...`, the effect set aside for now (VFX-4); `as sheet` after `ask`, the dialog forms, and `open stack` (DLG-7); `split ... as set` (ARR-12); `put ... into|before|after the selection` (also `the selectedText`, `the selectedChunk`) (SEL-6); `create folder`, through the new `Host::create_folder` (`xt` makes it with the folders above it; the default can't), with a file's permission (URL-5).
  Then 501 to 412: a block `if` closed by a one-line `else <statement>` with no `end if` (CTL-16); `visual effect barn` for `barn door`, `lock screen for visual effect ...` set aside (VFX-5); `select line -1`; `start|stop editing <group>`, set aside (EDT-1); `ask question ...`, `titled <title>` after `answer` and `ask` (DLG-5, DLG-8); `set the "name" of ...` and `set p["k"] of ...` without `the` (SET-4); `delete tObj` deletes the object the variable refers to (OBJ-23; was a syntax error) and `delete [the selection]` (SEL-6); `a[i, j]` as the key `i,j` (ARR-13); `return x for error|value`, read as plain `return` (HND-18, Provisional); `trueWord` read as `word` (CHK-13, Provisional); `the long seconds` (DAT-7); `$HOME`, an environment variable through `Host::env_var` (`xt` reads the process's; elsewhere empty) (ENV-1); `exit "handler"`.
  **`move` (MOV-1):**
  `move <object> [from p] to <points> | relative dx,dy [in <time>] [without waiting]` is read by the parser and done by the standard library's `xtMove` (`stdlib/move.xt`, in xTalk), which sets the loc about thirty times a second, waiting between steps or, without waiting, sending each step later; with no time, 200 pixels a second (Provisional).
  While parsing the object of `move`, `from` doesn't name an owner.
  Fixed on the way: `stdlib::kinds()` read every library module, and a module that the parser checks for properties without `the` (EXP-7) made startup wait on itself; it now reads only `parts.xt`.
  Dictionary entries may list `helpers:`, the library helper handlers they cover.
- **Survey of the maintainer's whole collection (2026-12-02), batch 1:** the survey tool (`crates/xt-stackfile/examples/survey.rs`) read 1,653 different stack files from the maintainer's Downloads, Desktop, and Documents (IDE toolsets, app bundles, and GPL checkouts skipped); 1,565 open, and 2,780 of their 25,206 scripts didn't compile.
  Batch 1 brought that to 2,353, with no script that compiled before failing now (checked script by script with `SURVEY_FAILED=1`): `private command` and `private function`, read and remembered but not enforced yet (HND-19; the largest group, which showed up as "Unexpected 'end'"); in an `if` condition, a comma list is one value on either side of `is`, `=`, `<>`, and `is within` (`if tColor is 0,0,0 then`) (OPR-5); any property without `the` when an object follows `of` (`thumbPos of me`), never for a chunk or object index or `it` (EXP-10); `num` for `number` where it counts (EXP-11); `answer files` (paths one a line, each granted; one file where the host can pick only one) and `answer directory` (DLG-9); `local a, b,` (VAR-3); symbols such as `∆` and a `?` in names (LEX-13); `sb`/`sbs` for scrollbars.
  Then batches 3 and 5, to 2,302, again with nothing newly failing: `lock messages` / `unlock messages` and `the lockMessages`, which hold back the engine's own system messages (the `closeCard` and `openCard` of `go`) until unlocked or the script ends, while `send` and `dispatch` still deliver (LCK-1); `lock|unlock moves|cursor|recent|menus|colorMap|clipboard|error dialogs`, remembered in `the lockMoves` and the like, changing nothing yet (LCK-2); `filter [lines|items of] c with|without|matching|not matching [wildcard [pattern]] p [into c2]` with `*`, `?`, and `[...]` patterns, case per `the caseSensitive` (FLT-1; `regex pattern` compiles and is an error when it runs, until regular expressions exist); `constant k = v, ...`, script-wide or per handler, put in place by the parser, allowed in object scripts, an error to put into (CST-1).
  Then batch 2, the names real stacks call most that nobody defined (about 550 uses across the collection): the modifier keys `the shiftKey`, `optionKey` (also `altKey`), `commandKey` (Command on macOS, Control elsewhere, as in LiveCode), `controlKey`, `capsLockKey`, and `the keysDown` (character numbers, X11 numbers for other keys, Provisional), reported by the backend through `Interpreter::set_keys` (KEY-4); `the screenMouseLoc`, `the mouseControl`, `the mouseStack` (`set_screen_pointer`), and `the mouseClick` (a click since the current event began, used up when read) (EVT-4); `the clickLine`, `clickText`, `clickChunk`, `clickCharChunk`, and `clickField`, where the last click landed in a field's text (`set_click_char`) (EVT-5).
  WebAssembly `xt_keys` and `xt_click_char`, and `sx`, `sy`, `over` on `xt_pointer`; the page tracks held keys on the document.
  Fixed on the way: a locked field's `mouseUp` was lost when focusing it redrew the card between press and release; it now comes on the release.
  Then batch 4, files and processes (2,301 to 1,974, nothing newly failing): **files (STR-1, STR-2)** `open file p [for [<encoding>] [text|binary] read|write|append|update]` (also `reading`, `writing`, ...), `read from file p [at n] for n [chars|bytes|lines] | until <text> | until eof|end|empty` into `it`, `the result` `eof` at the end, `write ... to file p [at n | at end]`, `close file`, `the openFiles`; done by the engine over `read_url` and `write_url` (opening reads the whole file, closing writes it back), so they work in every host, the web page's file store included, with the URL-3 permission; failures go in `the result`, as in LiveCode.
  **Processes (STR-3 to STR-5)** `open process <command line> [for read|write|update|neither]` (through `sh -c`, or `cmd /C`), `read from process`, `write ... to process`, `close process` (closes its pipes), `kill [signal] process`, `the openProcesses`, `launch [document|url] x [with app]`, and `read from stdin`, `write ... to stdout|stderr`, through one host call, `Host::process(ProcessCall)`, needing what shell commands need (level 6 and `allow_shell`); `xt` has them (`crates/xt-cli/src/processes.rs`, a reader thread per process), a web page shows stdout and stderr where `put` goes and has no processes.
  **Callbacks (STR-6):**
  `with message <m>` after `read` and `write` sends `m` with the name (and the data) once done, while the script goes on: a process's through `Host::poll_events`, as sockets do, a file's as soon as nothing else runs.
  **`specialFolderPath(name)` (STR-7)** in the standard library, from host info `folder.<name>`.
  Then **the default folder (FLD-1, FLD-2)**: `the defaultFolder` (also `the directory`), settable to a folder that exists (else `the result` is `can't open directory` and it stays), starting at the host's `current_folder` (`xt`: where it was run; a web page: empty); relative paths in `url "file:..."`, `open file`, `open stack`, `save stack as`, `there is a file`, `create folder`, and `start using file` start there; `the files`, `the folders`, and LiveCode 8's `files(path)`, `folders(path)`, through `Host::list_folder` (which may answer later, so a page lists its file store through JavaScript), sorted, with the file permission (URL-3).
  `files` without `the` or parentheses stays a variable.
  `names::engine_functions()` lists the functions the engine handles itself (`shell`, `files`, ...) for the dictionary and the survey.
  `the detailed files` and `the detailed folders` (also `the long files`), one line each of eleven items as remembered from LiveCode: the name URL-encoded, size, resource fork size, created, modified, accessed, backed up (seconds), owner, group, permissions (octal), creator and type, empty where unknown (`FileInfo::line`; Provisional) (FLD-3); `urlEncode` and `urlDecode` on bytes (URL-6).
  Then **`play` (SND-2 to SND-4)**, HyperCard's and LiveCode's forms: `play <sound> [looping] [tempo n] [<notes>]`, `play audioClip|videoClip <name>`, `play stop` (also LiveCode's `stop playing [audioClip <name>]`, SND-6), and `the sound` (the name, or `done`).
  The engine finds the sound: an audioClip in the current stack (its `text` is its sound file), else notes in a voice (`music.rs`: HyperCard's note strings as remembered, Provisional, except that a note without its own octave or length keeps the previous note's (confirmed by the maintainer, 2026-12-02), and that `.` or `3` with no length letter (`e.`) is invalid but plays at the previous note's length (running status, a quarter note at first) with a host warning, not an error, and an unreadable note is skipped with a warning, as HyperCard skipped it (maintainer, 2026-12-02; SND-4); default tempo 120 quarter notes a minute, as in HyperTalk (confirmed by the maintainer, 2026-12-02); voices `harpsichord`/`piano` (the default for any other name, maintainer 2026-12-02), `flute`, `synthboing` (synthesized), and `boing`, the maintainer's own recording (`src/sounds/boing.wav`, 8-bit at 11,127 Hz, built in) pitch-shifted per note, middle C as recorded (Provisional), read by a small PCM WAV reader (`read_wav`, 8- or 16-bit, any channels and rate) that can later play notes on a clip's sample, our own synthesis into a 16-bit WAV, never Apple's samples; **unquoted play sentences (SND-5):** `play harpsichord c4q e g#` takes the rest of the line (to a newline or `;`, `\` and `¬` continuing) as the notes; on a `play` line the lexer keeps `#` and `.` in a word (`c#4q.`), and the parser joins tokens written without spaces (`60q`); quoted text, parentheses, or one non-note word are an expression), else a sound file read through `read_url` (default folder, URL-3); not found puts the reason in `the result`.
  Hosts only play bytes: `Host::play(&Sound)`, `stop_sound`, `sound`; `xt` writes a temporary file and runs the system player in a thread (`crates/xt-cli/src/sound.rs`: `afplay`; `paplay`/`aplay`/`ffplay`; PowerShell's SoundPlayer); the page gets `sounds` and `stopSound` in the run answer, plays an `<audio>` element, and reports the end with `xt_sound_done`.
  Not yet: a videoClip's picture, notes played on a clip's sample, `the loudness` applied.
- **Selected objects (built 2026-12-03, SEL-8), as remembered from LiveCode:**
  `select <object> [and <object> ...]` (controls only; a script's own `on select` wins), `select empty`, `the selectedObject` / `the selectedObjects` (references, one a line), `the selected of <object>`, and `selectedObjectChanged` to the current card.
  `delete the selectedObjects` deletes each.
  **Synonyms (SEL-9, 2026-12-05):** `selObj`, `selObjs`, and `selectedGraphic` are the selectedObject (parser `property_synonym`), and `selectedObject()` and `selObj()` call it, as OpenXTalk Beyond's Dictionary lists and its engine reads them.
  **A menu button's selection (SEL-10, 2026-12-09, maintainer: OpenXTalk Web Playground's menuPick handlers):** `the selectedLine of <button>` is `line <menuHistory> of button id <n>`, and `the selectedText of <button>` the chosen item; empty before a choice.
  **Call forms (EXP-12, 2026-12-05):** a built-in function read with `the` can be called with empty parentheses (`mouseH()`, `selectedText()`), from the parser's `CALL_FORMS` list; properties have no such form.
  **exists (OBJ-42, 2026-12-05):** `exists(<object>)` and `existence(...)` are `there is a` as a function (parsed into `Expr::ThereIs`): an object, or a value holding its reference; a chunk, other text, or a deleted object is false, never an error, as observed in OpenXTalk Beyond (its Dictionary says a chunk is true, but its engine gives false).
  **currentCard (OBJ-41, 2026-12-05):** the short name of the card a stack shows (`card id N` with no name); setting it goes there as `go` does, by name, number, or that reading, and a card the stack doesn't have changes nothing, as observed in OpenXTalk Beyond.
  Selecting objects clears the text selection and the reverse (by script).
  Kept in `World::selected`, never saved.
  The view marks them (`selected`), and the page draws "marching ants" over the card.
  Not yet: selecting by clicking, resize handles (with the authoring tools, 5.23), several objects in `set`, `delete the selection` for objects.
- **Drag and drop (built 2026-11-29, DRG-1, DRG-2), names as remembered from LiveCode:**
  `the dragData` (an array by type: `text`, `files` one per line, `html`), read whole or as `the dragData["files"]`, and settable, also by key (`the NAME[key]` for a global array property); `the acceptDrop`, `the dragAction` (`copy`, `move`, `link`, `none`), `the dragSource`, `the dragDestination` (DRG-1).
  A backend calls `Interpreter::set_drag` (data, destination), sends `dragEnter`, reads `drag_state` (accepted, action), sends `dragMove`, `dragLeave`, and on a drop `dragDrop`, then `end_drag`; a field accepts dropped text unless a handler says otherwise; dropped files count as chosen by the person (URL-3) (DRG-2).
  The web page does this for files and text dropped from outside, reading dropped files into its file list; a browser shows only the kinds of data during the drag, so the contents arrive at the drop.
  WebAssembly `xt_drag`, `XtEngine.drag`.
  Not yet: drags that start inside the stack (`dragStart`, `dragEnd`), native backends.
- **Libraries and tools (2026-11-29):**
  `start using stack "Lib"` / `stop using stack` put a stack's handlers in the message path after the objects, most recent first, with `me` the library, sending `libraryStack` and `releaseStack`; `the stacksInUse` (LIB-7).
  `insert script of x into front` (or `back`) and `remove script` put any object's script before the objects, or after the libraries; `the frontScripts` and `the backScripts` (LIB-8, 2026-12-04).
  A handler reached by `pass` remembers where on the path it was found, because an object can be there twice.
  `choose <name> tool` and `the tool` (TL-1).
  With the pointer tool the mouse selects, moves, and resizes controls, Delete deletes them, and `undo` and `redo` go through up to 100 steps (EDM-1 to EDM-11, 2026-12-04, `interp/edit.rs`, `stdlib/edit.xt`); other tools are only remembered.
  Option-click (Alt-click) selects a control whose `cantSelect` would make it act as in Browse (EDM-13, 2026-12-05): `EditEvent::Press { any: true }`, caught by the page before the control sees the press or the click.
  The backend reports presses and boxes (`edit_event`), and the engine holds back the person's clicks and keys (`edit_holds_back`).
  Assumed: choosing another tool lets go of the selection, and a control whose `cantSelect` is true inside a selectable group isn't usable on the page.
  Choosing another tool sends `newTool` (EDM-1, 2026-12-04), and the page's Tools palette (`web/tools.xtstack.html`), opened from the page's Tools menu, chooses Browse or Edit.
  **The maintainer's tools palette in the page (EDM-1, 2026-12-10):** `web/tools.xtstack.html` is now the maintainer's SVG Tools palette, renamed Tools: every tool (browse, pointer, the button, field, scrollbar, image, player, and graphic kinds, the paint tools) in sections that open and close, color swatches, widget kinds, and a grip that sets its columns; choosing one sets the tool and its template (TPL-1) and paint settings (PNT-4). It follows the tool every half second (its `toolsSync`). Closing it chooses the browse tool, as the first palette did. Undo and Redo are in the page's Edit menu. Its widget icons are Material Icons (Apache-2.0, CLEANROOM.md), in place of icons from other projects' widget packages; only the SVG Icon kind is registered here, so the others answer that they aren't loaded.
  Assumed from the Dictionary's example: the name comes without the word `tool`.
  Long operator chains compile without recursion (CMP-1).
- **References**: `card 3`, `button "OK"`, `card id 12`, `first card`, `last button`, `next card`, `previous card`, `any card`, `this card`/`this stack`/`this background`, `button 1 of card 2`, `button 1 of stack "Tools"` (a control asked of a stack is on that stack's current card, as in LiveCode, OBJ-25), `this card of stack "Tools"` (the card it shows, OBJ-27), `btn id item 1 of tList` and `fld line 2 of tNames` (a chunk names the object without parentheses, OBJ-28), `me`, `the target`, a variable holding a reference.
  A name or number that is not a literal needs parentheses: `button (tName)`.
  `me` is effectively reserved.
- **Counts**: `the number of cards`, `the number of buttons of card 2`.
- **Moving a group moves its parts (OBJ-18, built 2026-11-29):** when a group's left or top changes (through `rect`, `loc`, `left`, `top`, ...), every part inside it, nested groups' parts too, moves by the same amount; resizing a group moves nothing. As remembered from HyperCard and LiveCode; check.
- **By name, controls are found in groups and the background (OBJ-17, built 2026-11-28):**
  `button "x"` (any control kind) looks first at the card's own parts, then inside its groups and on its background and in the background's groups, nearest first, as LiveCode does as remembered.
  Numbers (`button 2`) and counts still mean the card's own parts.
- **Card and background controls (OBJ-30, built 2026-12-04):** `card field 1` and `bg field 1` pick the layer, by number and name, and `the number of card fields` counts it. Before, the prefix was read and ignored.
- **`HCAddressing` (OBJ-31, built 2026-12-04):** a stack property, false by default.
  When true, as observed in OXT: `field` without a prefix is on the background and other controls are on the card; names and ids start with `card` or `bkgnd`; the style `menu` reads `popup`.
  Kept by OXT import (stack flag 22).
  Not as in OXT yet: without it, numbers and counts leave out background and grouped controls (`docs/design/backgrounds.md`, step 3).
- **Kept HyperCard ids (OBJ-43, maintainer 2026-12-05):** in HyperCard a part's id is unique only on its card or background, so an imported button or field keeps it as the property `hcID` beside its stack-wide id (MHC-11).
- **`create`'s name is an expression (OBJ-44, 2026-12-10, as in LiveCode; found in the maintainer's Window Manager stack, `create graphic "Screen " & tN`):** it ends at `in` or `as`. A statement outside an object's handlers now names its script line.
  With `HCAddressing` on, `the id` (and the short and abbreviated ids, and the name of an unnamed part) give the kept id, and `button id 7` looks for it on the card meant, in the layer meant (`card`, `bkgnd`, or as OBJ-31 says without one), before falling back to the stack-wide id; text references such as `card button id 7` do too, on the current card.
  `the long id` stays the stack-wide reference, so it finds the part from anywhere.
  Without `HCAddressing`, `hcID` is an ordinary stored property and ids are the stack-wide ones.
  Not yet: a copied or new part doesn't get a HyperCard id of its own.
- **Text and hilites for each card (OBJ-32, built 2026-12-04):** a background field has a text for each card unless its `sharedText` is true, and a background button a hilite for each card if its `sharedHilite` is false, as observed in OXT.
  The field holds the text of the card its stack shows; `World::bring_in` swaps it when another card is shown, and for one instruction when a script uses `field "N" of card 3`.
  `find` searches every card's text.
  Saved with the card (SFH-13, `<xt-oncard>`, format 2, written only when needed).
  OXT import keeps each card's text, but not yet `sharedHilite`.
  A file from before opens with `sharedText` true where a background field has text.
- **Backgrounds are groups (OBJ-33, built 2026-12-04; design in `docs/design/backgrounds.md`):** a background is a group whose `backgroundBehavior` is true.
  A shared group's owner is the stack, and each card's `children` list also has the shared groups placed on it, so that list is the drawing order.
  `place` and `remove`; `delete` takes it off every card.
  Inside the engine a background keeps its own kind word (`ObjKind::Background`, so `background id 5` still works), and `kind_matches` lets `group` find it.
  New stacks have no background (maintainer, 2026-12-04), and an unused one in an older file is left out when it opens.
  `create menu` makes the menubar a background on every card.
  Messages go to the card, its backgrounds from front to back, then the stack.
  Saved as `xt-background` for the one at the back and `<xt-placed>` for the others (SFH-14).
  Not yet: `set the layer`.
- **Numbers follow the layers (OBJ-34, built 2026-12-04):** imported scripts must run unchanged (maintainer, 2026-12-04), so `button 3`, `the number of buttons`, and a name used twice work as observed in OpenXTalk: every control on the card in layer order, going into groups and backgrounds.
  `bg`/`cd` leave one layer out, and so does `HCAddressing`.
  What a scripted kind is made of isn't counted.
  `background 1` counts every group that isn't inside another one, and `this background` is the furthest back.
  `place` puts a group in front, and setting `backgroundBehavior` leaves its layer alone; only `create background` starts at the back.
- **`the current card` (OBJ-35, built 2026-12-04):** the same as `this card`, also for `stack` and `background`, as MetaCard's IDE writes it. A variable named `current` still works. `answer file ... with type a or type b` (DLG-4) comes from the same scripts.
- **Names are references (NAM-2, built 2026-12-04):** text such as `button "OK" of group "G" of card "Main"`, which `the name`, `the long name`, and `the long id` give, works wherever an object does (`World::lookup_name`), as imported scripts expect.
- **Layers (OBJ-36, built 2026-12-04, as observed in OpenXTalk):**
  `the layer` of controls and cards, and `set the layer ... to top`, `bottom`, or a number.
  A control moves around groups, never into one; one inside a group can't move (`relayerGroupedControls` isn't built).
  `card 2 of background "Nav"` counts the cards that show it.
  `go background "Nav"` goes to a card that shows it, as in HyperCard; OpenXTalk accepts it and stays.
- **The default stack (WIN-14, built 2026-12-04, as observed in OpenXTalk):**
  `World::current_stack` is the default stack, and what is drawn is the front one (`World::open`).
  `send`, `dispatch`, timers, and `getProp`/`setProp` handlers run with their object's stack as the default (`Frame::default_before`); events run with the front stack, not counting palettes (the topStack, WIN-19, 2026-12-05).
- **MetaCard's forms (built 2026-12-04, as observed in OpenXTalk):** a button's text reads and changes like a field's, and `menuItem 2 of button "Edit"` is a line of it (BTN-3); `the number of layers` counts controls; `go card tCard - 1 of stack "x"` takes arithmetic without parentheses, in `go` only (GO-3); `set label btn 1 to "x"` needs neither `the` nor `of`.
- **Button styles (BTN-4, built 2026-12-09):** `transparent`, `opaque`, `rectangle`, `roundRect`, `shadow`, `oval`, and `default` are drawn as HyperCard drew them, beside `standard`, `checkbox`, `radioButton`, and `menu`; a style the page doesn't know is drawn as `standard`; the first step of the more standard controls (`docs/design/standard-controls.md`).
  Also `format()` (FMT-1, `printf.rs`) and the `token` chunk (CHK-17).
- **Corners (OBJ-40, 2026-12-04):** every object with a rect has `topLeft`, `topRight`, `bottomLeft`, and `bottomRight`; setting one moves the object. A card's rect is `0,0` to its stack's size and can't be set.
- **Scrolling a card (WIN-15, 2026-12-04, from HyperCard's help):**
  `the scroll of card window` is the card's point at its window's top left.
  HyperCard's card has a size of its own that its window can be smaller than; ours has the stack's size, so a window scrolls as far as the visible controls outside it, to the left and top too, and a value past that stops there (HyperCard ignores it).
  The engine's places stay card places: only the backend's drawing and its pointer places are shifted.
  `card window` is `this stack`.
- **`formattedRect` and `the effective rect` (MSR-2, WIN-16, 2026-12-04, as observed in OpenXTalk):** the first is around what a card or group shows. The second adds a window's frame, which the page reports after drawing (host info `frame.<stack>`), so a window not drawn yet has none.
- **Covered windows (TMR-6, 2026-12-04):** browsers, and macOS for a web view nobody can see, slow a page's timers to about one a second.
  So a hidden page's waits and delayed messages are counted by a worker (`web/timer.mjs`), and `xt-app` turns off the web view's background slowing.
  Both are needed: measured on a Mac with the window fully covered, a 20 ms wait took 400 ms or more before, 115 ms with the worker alone, and 24 ms with both, as in front. wry's setting needs macOS 14 and does nothing on Windows and Linux.
  `NSAppSleepDisabled` made no difference in a 15-second test.
- **Marking by condition (MRK-3, MRK-4, 2026-12-04):**
  `mark cards where ...` makes each card current for a moment (`World::visit`), without showing it or sending messages.
  The card from before comes back however the condition ends, errors included.
  `mark cards by finding` looks as `find` does, but wants each word anywhere on the card, as the Dictionary says.
- **Scrolling fields (SCL-1, SCL-2, 2026-12-04):**
  `vScrollbar` and `hScrollbar`, and `scroll`, `vScroll`, and `hScroll`, with `scrollbarDrag`.
  A field that never set its scrollbars shows one when its text needs it, unlike OpenXTalk, so text in older stacks stays reachable.
  The page keeps each field's place across redraws.
  An imported field's own scrollbars become these properties; those of fields inside groups are still read as controls, and groups don't scroll.
- **Grouping and copying (GRP-1, GRP-2, CPY-1 to CPY-3, 2026-12-04):**
  `group`, `ungroup`, `clone`, `copy`, `cut`, `paste`, and `the clipboard`.
  A copy is the tree that saving makes (`World::copied`), put back with new ids (`World::add_copy`).
  A card copied within its stack shows the same shared groups; in another stack it gets copies of them.
  The clipboard is the engine's own and holds objects or text (CPY-4, 2026-12-05): `put x into the clipboard` (from HyperCard stacks, `before` and `after` too) and LiveCode's `the clipboardData["text"]` set its text, `the clipboard` then gives `text`, and copying objects replaces it; `Host::copy_text` hands the text to the host, which on the web page writes it to the system's clipboard where the browser allows. Reading the system's clipboard is not built yet.
  Assumed, not observed in OpenXTalk: where a cloned card goes, and that `group` and `ungroup` without an object select the result.
- **Geometry, our own format (maintainer, 2026-12-04; planned):** libreXTalk will have one geometry property of its own, free to go beyond OpenXTalk's.
  Importing a stack turns `cREVGeometry` into it, and a later exporter for OpenXTalk, LiveCode, and Revolution turns what they can express back, with a note for what they can't.
  Scripts that read or set `cREVGeometry` must still work, and settings ours doesn't know are kept for the way back.
  Until that format is designed, the library reads `cREVGeometry` itself, and nothing of ours is added to it.
- **Geometry (built 2026-12-04, `stdlib/geometry.xt`):** controls move and stretch with their window by the settings OpenXTalk's Geometry pane stores in `cREVGeometry`.
  It is in the standard library, not in the page's window manager, so every backend has it: a window only reports its size.
  It runs on `resizeStack` (GEO-1), on `preOpenCard` (GEO-2, so a card that wasn't showing catches up), and for `xtUpdateGeometry` (GEO-3); `xtCacheGeometry` works the distances out again (GEO-4, as its dictionary entry says; in OpenXTalk 0.2.8 it was seen to change nothing).
  A script that changes a stack's size now sends `resizeStack` too, to the card (WIN-10).
  **LiveCode's names (LCN-1, maintainer, 2026-12-05):** our handlers never begin with `rev`, so scripts written for LiveCode reach them through a table in the engine (`COMPAT_NAMES` in `interp.rs`): `revUpdateGeometry` goes to `xtUpdateGeometry`, and `revCacheGeometry` to `xtCacheGeometry`.
  The name is looked up as written first, so a script's own handler of the LiveCode name comes first, and `pass` goes on to ours; `send`, `do`, and `dispatch` work the same.
  Scripts are never rewritten on import, so there is nothing to undo on export.
  In a native app the stack follows the real window's size (STA-7, `screen.mjs`), and the window follows the stack when a script resizes it (STA-8, 2026-12-04): each size is sent only if it isn't the one they last agreed on, so a person's dragging is never answered with an older size.
  If the system gives another size, the stack takes that.
  **Place (STA-9, 2026-12-04):** in a native app a stack's place is on the real screen.
  `the screenRect`, `the screenRects`, and their `working` forms are the computer's (WIN-4): AppKit and GDK tell what the system keeps for itself; on Windows the page knows it for its own screen only.
  **The command line's screens (SCN-4, maintainer, 2026-12-10: a script run by `xt` may draw in a way of its own and needs the monitors' sizes and arrangement):** `xt` draws no windows, but its host asks the system for the screens, the main one first: macOS through AppKit's `NSScreen` (`osascript`; the first screen is the one with the menu bar; rectangles turned over to count down from its top), X11 through `xrandr --query` (primary first; no working areas, so they are the whole screens), Windows through `System.Windows.Forms.Screen` (PowerShell); asked again after 2 seconds (`crates/xt-cli/src/screens.rs`). With no display they are empty, as before.
  **The screen's color and name (SCN-1, 2026-12-10, as observed in OXT-Beyond on macOS):** `the screenDepth` (the main screen's bits per pixel: 32 where there is a screen unless the host knows better, 24-bit color counted as 32; 0 with none), `the screenColors` (2 to the screenDepth), `the screenType` (DirectColor above 16 bits, TrueColor to 16, PseudoColor to 8, StaticGray at 1, empty with none), `the screenName` and `the screenVendor` ("local Mac" and "Mac OS" on a Mac, the DISPLAY on X11, else empty); each also a function.
  **How the screen is drawn (SCN-2, 2026-12-10):** `the screenGamma` (2.2), `the screenNoPixmaps` and `the screenSharedMemory` (false) are settings (SET-5), remembered for scripts that set them.
  **Which screen a stack is on (SCN-3, 2026-12-10, from OXT-Beyond's dictionary):** `the screen of <stack>` is the line of the screenRects holding its window's center, else the nearest screen; empty with no screens. `the effective screenRect(s)` is the same as the plain form (effective counts a phone's keyboard, which no host has).
  They are read when the app starts and whenever its window moves, changes size, or comes to the front.
  A script that moves its stack moves the window, and dragging the window moves the stack, with `moveStack`.
  The window opens where the stack was saved, if that is on the screen.
  Other stacks are still drawn inside that window: relative to it, kept where they can be seen, and moved along when the person drags it.
  Where the system doesn't tell a program its window's place, the window is the screen, as before.
  **Text and limits (2026-12-04):**
  `dontClipText` grows a button or field whose text would be cut off, unless `showHScroll` or `showVScroll` lets it scroll that way (GEO-5); the page's fields always show a scrollbar when they need one, so those settings do nothing else, and there is no `hScrollbar` or `vScrollbar` property yet.
  `minLeft`, `maxRight`, `minTop`, and `maxBottom` move a control back (GEO-6).
  Differences from OpenXTalk, on purpose: there a field's scrollbars follow its text as it was before the resize, and a control with one stretching edge grows with each resize once that edge is past its limit.
  `the formattedWidth` and `the formattedHeight` (MSR-1) ask the host (`Host::measure`), which may answer later; with no answer the engine estimates.
  `measureText(text, object [, "width" | "size"])` (MSR-2, 2026-12-10, from LiveCode and OpenXTalk; needed by the maintainer's tools palette) asks the host the same way, with the text in the control's view as `measuretext`: the page measures that text alone in the control's font, in layout pixels; with no answer, an estimate from the text size. The object is a reference, parsed as in `exists()`. `"bounds"` isn't built and is an error.
  Not built: the pane itself.
- **Marked cards (built 2026-12-04):** `mark` and `unmark` a card or `all cards` (MRK-2); `first|next|previous marked card`, `marked card 2`, and `the number of marked cards` (MRK-1), a kind of card the parser reads as one word. Not built: `mark cards where ...` and `by finding`.
- **Forms from MetaCard 1.4 to 2.1 stacks (2026-12-04, each compiles in OpenXTalk):** a one-line `else if` may end its `if` with no `end if` (CTL-18: a handler is read our way first, then that way); `put "x" into the clickLine` and the like (EVT-6); `short name of x` without `the`; `window` and `wd` are stacks; `the number words in x`; `replace ... on x`; words after `end handler`.
  Lines outside an imported script's handlers are ignored, with a note (OXT-15); typed here they stay an error.
  `print` and `answer page setup` compile and stop with an error where they run, until printing is built (PRN-1).
- **Commands**: `create button "OK" [in card 2]` (reference in `it`), `delete button 1` (cannot delete the last card, the last stack, or a background cards use), `go [to] card 2 | next | previous | first | last | stack "x"` (sends `closeCard` then `openCard`), `send <message> to <object>` (waits for the handler), `pass <message>`, `show`/`hide`, `set the <prop> of <object> to <value>`.
- **Scripts**: `set the script of <object> to "<handlers>"` compiles at once, handlers only, errors reported at the `set`. Script text can use `;` as newline. Quotes inside a script string need the `quote` constant, which is clumsy (a better syntax is planned).
- **Message path** (objects only): control, groups, card, the card's background, stack, then engine-level handlers.
  The target design inserts user libraries and the standard library (section 5.3).
  Unhandled system messages (`mouseUp`, `openCard`, ...) are ignored; other unhandled messages are errors.
  `me` is the object whose script is running; `the target` is the object the message was first sent to.
- **Presentation roles** for backends: stack = Window, card = Viewport, group = Container, button = PushButton/Checkbox/RadioButton/PopupMenu by style, field = TextField/TextArea, scrollbar = ScrollBar, image = Image, graphic = Shape; background has none.
  Backends register native widgets per role; missing roles fall back to drawn widgets.
  Planned: player = MediaPlayer, browser = WebView (5.19).

---

