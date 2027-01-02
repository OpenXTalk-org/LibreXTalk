# Where xTalk words come from

Where each word of the dialect came from, what it does, and where libreXTalk stands with it (maintainer, 2026-12-12).
The dictionary (`docs/dictionary/`) is the full reference for the words we have; this list also holds the ones we don't have yet, and says which dialect and version each first appeared in, as far as our sources show.
Add or update a row whenever a word is checked against a dialect, added, or found missing; the sources are in `CLEANROOM.md`.

**Status:** *built* (in libreXTalk, with a dictionary entry), *planned* (to build), *stored* (kept and read back, not acted on yet), *not planned* (with the reason).

**Sources, by short name:**
- **HC 1.0**: HyperCard 1.0, the 1987 User's Guide and 1987-88 books (the dialect's base level).
- **HC 2.2**: Apple, *HyperCard Script Language Guide*, 1993.
- **HC 2.3**: Beekman, *HyperCard 2.3 in a Hurry*, 1996 (a tutorial, not a full reference).
- **HC 2.4**: *HyperTalk Reference 2.4*, also for 2.4.1, a bug-fix release. Nothing yet for 2.3.5.
- **OXT**: OpenXTalk, as OXT-Beyond's dictionary documents it or as observed in OXT-Beyond (dated).
- **LC**: LiveCode, from its documentation. **MC**: MetaCard.
- **OX**: the OpenXION dictionary's "Supported By" lists (GFDL; facts only). Where it says HyperTalk 2.2 and no HyperCard book is cited, the claim is still to check.

## Mouse and click

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `arrayEditor` | libreXTalk 2026 | A nested array shown as a tree and edited; the Tree View widget opens as one | built | TRV-1 |
| `arrayData`, `hilitedElement`, `hiliteChanged`, `actionDoubleClick` | LiveCode 8 (the Tree View widget) | An arrayEditor's array, its chosen element's path, and its messages | built | TRV-1, TRV-2 |
| `element <n> of`, `put ... into element <n> of`, a chunk of one (`char 2 of element 3 of tList`) | xTalk Builder (`element 1 of tMyList`); SenseTalk pads past the end; a chunk inside one as a target is libreXTalk's (SenseTalk 26.4 reaches list items as `item`/`list item` and nests puts in text only; Oracle Media Objects' `member` is a group's object reference, read-only) | An element of a list by position, read, put into, deleted, and its chunks changed | built | ARR-17, ARR-18 |
| `is a property list`, `as a property list`, `propertyList` | SenseTalk (Eggplant Functional reference, stk-property-lists) | Another name for a dictionary in `is a`, `is strictly a`, and `as a` | built | ARR-19 |
| `timeScale`, `startTime`, `endTime`, `playSelection`, `showSelection` | MetaCard / LiveCode 1.0 (player) | A player's time units, its selection, and whether only the selection plays or shows | built | PLY-4, PLY-5 |
| `loadedTime` | LiveCode 6.7 (player) | How far a player can play yet | built | PLY-4 |
| `prepare videoClip` | MetaCard / LiveCode 1.0 | Loads a movie before it plays | built (finds it; media streams) | PLY-6 |
| `mediaTypes`, `trackCount` | LiveCode 1.0 (player) | What kinds of media a movie has, and how many tracks | built (as far as the browser tells) | PLY-7 |
| `mirrored` | LiveCode 6.7 (player) | A player's picture flipped left to right | built | PLY-10 |
| `showBadge` | MetaCard / LiveCode 1.0 (player) | With the controller hidden, a badge that shows it | built | PLY-11 |
| `the movie`, `the movies` | MetaCard / LiveCode 1.0 | The videoClip `play` is playing, or `done` | built | PLY-12 |
| `play pause`, `play resume`, `play step forward`, `play step back` | MetaCard / LiveCode 1.0 | Pause, resume, or step a videoClip `play` started | planned (with videoClips shown as pictures) | PLY-3 |
| `looping`, `playRate`, `playLoudness`, `showController`, `callbacks`, `currentTime`, `duration` | MetaCard / LiveCode 1.0 (player) | How a player plays, and where it is | built | PLY-1, PLY-4 |
| `record sound file`, `stop recording`, `the recording`, `recordLoudness` | MetaCard / LiveCode 1.1 (OXT Dictionary) | Record from the microphone | built, not on Windows | REC-1, REC-3, REC-5 |
| `answer record`, `recordRate`, `recordSampleSize`, `recordChannels`, `recordFormat`, `recordCompression`, `recordInput` | LiveCode 2.0 (OXT Dictionary) | How sound is recorded | built; only WAV, without compression | REC-2, REC-7 |
| `record sound <name>` | libreXTalk | Record into a new audioClip | built | REC-3 |
| `tracks`, `enabledTracks` | MetaCard / LiveCode 1.0 (player) | A QuickTime movie's tracks, and which play | not planned yet (browsers don't list tracks the same way) | PLY-3 |
| `pan`, `tilt`, `zoom`, `nodes`, `currentNode`, `hotSpots`, `constraints`, `hotSpotClicked` | MetaCard / LiveCode 1.0 (player) | QuickTime VR panoramas | not planned (QuickTime VR is gone) | PLY-3 |
| `playDestination`, `dontRefresh`, `movieControllerID`, `alwaysBuffer` of a player | MetaCard / LiveCode 1.0 | Where sound goes, redrawing, the QuickTime controller, an offscreen buffer | not planned (QuickTime-specific or no effect in a browser) | PLY-3 |
| `Movie` (external command) | HyperCard 2.2's QuickTime Tools stack (to check) | Plays a QuickTime movie in a window | not planned (an external; players do this) | PLY-3 |
| `webVideo` | libreXTalk (2026-12-22) | A player for a YouTube, Vimeo, or Dailymotion page, through the site's own embedded player | built | PLY-9 |
| `brushHardness` | libreXTalk (2026-12-22) | How hard the edge of a round brush or the round eraser is, 0 (all fade) to 100 (the hard edge) | built | PNT-25 |
| `brushSpacing` | libreXTalk (2026-12-23) | The distance between a brush's dabs along a stroke, as a percent of its width, 1 to 200 | built | PNT-26 |
| `brushOpacity` | libreXTalk (2026-12-23) | How opaque a whole stroke is, 0 to 100; a stroke never darkens where it overlaps itself | built | PNT-27 |
| `lasso` (`choose lasso tool`) | HC 1.0 (Vaughan 1988; Goodman 1990) | Chooses pixels inside a loop the mouse draws, then snaps inward to the paint, keeping blank space closed in by paint; Option keeps the whole loop. MetaCard didn't support it (MetaCard Concepts and Techniques: "not supported (yet)"); OXT accepts the name (`the tool` gives `lasso tool`, and the pointer becomes the lasso cursor), but dragging with it does nothing, and its Tools palette has no icon for it (OXT-Beyond 9.7.1-BeyondEngine, observed 2026-12-23); libreXTalk follows HyperCard | built: the selection keeps its shape after the mouse is let go, outlined by marching ants (2026-12-23) | PNT-22, PNT-28 |
| `brushPattern`, `penPattern` | HyperCard 1.0 (the Patterns palette), MetaCard (as settings) | The picture the brush and fills, or the pencil and lines, paint with, tiled | built (painting, 2026-12-23) | PNT-30 |
| `slices` | MetaCard (the Paint Properties palette's "slices"; MetaCard Guide), OXT (Dictionary: 16 by default) | The angles a line may take with Shift down | built | PNT-31 |
| tonal brushes 210001 to 210012 | libreXTalk (2026-12-23) | Twelve brushes that cover parts of pixels; image brushes paint by alpha or gray | built | PNT-29 |
| `brushSVG` | libreXTalk (2026-12-23) | A brush's picture as SVG, for palettes | built | PNT-32 |
| `clickH`, `clickV`, `clickLoc` | HC 1.0; HC 2.2, HC 2.4 | Where the last click was | built | EVT-2 |
| `clickChunk`, `clickLine`, `clickText` | HC 2.x; LC, OXT | Where in a field's text the last click was | built | EVT-5 |
| `clickField` | LC, OXT; not in HC 2.2 to 2.4 | The field last clicked | built | EVT-5 |
| `mouseEnter`, `mouseLeave` | HC 1.0; HC 2.2 to 2.4 | Sent as the pointer comes onto and leaves a part; with `the target`, HyperCard's way to know what is under the pointer | built | EVT-3 |
| `mouseWithin` | HC 1.0; HC 2.2 to 2.4 | Sent again and again while the pointer is over a part | built (sent only to scripts that handle it, without flooding) | EVT-18 |
| `mouseMove` | MC, LC 1.0, OXT; not in HC | Sent as the pointer moves, with its place on the card | built | EVT-18 |
| `mouseRelease` | MC, LC 1.0, OXT; not in HC | The button let go away from the part pressed | built | EVT-17 |
| the button's number (`mouseDown pButton`), `mouse(3)` | MC, LC 1.0, OXT; not in HC | Which mouse button: 1, 2 the middle, 3 the right | built | EVT-16 |
| `mouseControl`, `mouseStack` | MC, LC, OXT; not in HC 2.2, 2.3, 2.4 | The control or stack under the pointer | built | EVT-4 |
| `mouseChunk`, `mouseCharChunk`, `mouseLine`, `mouseText`, `mouseChar`, `clickChar` | LC, OXT | Where in a field's text the pointer is, as the click functions say of the last click; the character clicked | built | EVT-19 |
| `focusedObject` | LC, OXT | The control with the keyboard focus, else the card | built | EVT-20 |
| `grab` | MC, LC, OXT; HC to check | A control follows the pointer while the button is down | built | EVT-21 |
| `linkColor`, `linkHiliteColor`, `linkVisitedColor`, `underlineLinks` | LC, OXT | How link text is drawn: global, or a stack's own | built (global defaults to check) | STY-10 |
| `clickStack` | MC, LC, OXT; not in HC 2.2 to 2.4 | The long name of the stack last clicked in | built | EVT-14 |
| `controlAtLoc(point)` | LC 6.0, OXT; not in HC | The control at a point on the card, as `control N` | built | EVT-15 |
| `controlAtScreenLoc(point)` | LC 6.0, OXT | The same at a point on the screen | built | WIN-39 |
| `clickControl`, `clickObject`, `cardImage` | in no dialect we have checked (OXT, HC 2.2 to 2.4) | — | not planned: use `controlAtLoc(the clickLoc)`, `the target`, or `export snapshot` | |
| `dragStart`, `dragEnd`, `dragEnter`, `dragMove`, `dragLeave`, `dragDrop`, `the dragData`, `dragSource`, `dragDestination`, `dropChunk` | LC 2.0, OXT; not in HC | Drag and drop, out of and onto controls | built | DRG-1 to DRG-5 |
| `dragAction`, `allowableDragActions`, `dragImage`, `dragDelta` | LC 2.9, OXT | What a drag does, how it looks, and how far it takes to start | built | DRG-4 |
| `dragImageOffset` | LC 2.9, OXT | Where the image is beside the pointer | stored | |
| `rawDragData`, `fullDragData` | LC 8.0, OXT | The same data by the system's types | built | DRG-7 |
| `the clipboardData` | LC 2.0, OXT; not in HC | The clipboard by kind | partial: formats aren't made from one another | CPY-4, CPY-5 |
| `the rawClipboardData`, `the fullClipboardData`, `lock clipboard`, `unlock clipboard` | LC 8.0, OXT | The clipboard by the system's types; each kind apart; kept still meanwhile | built | CPY-6 |

## Cards and stacks

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `the currentCard` | LC, OXT | The short name of the card a stack shows | built | OBJ-41 |
| `the cardNames`, `the cardIDs` | MC, LC, OXT; not in HC 2.2 to 2.4 | A stack's cards (or a background's), one a line | built | OBJ-46 |
| `the childControlNames`, `controlNames`, `groupNames`, `backgroundNames`, `sharedGroupNames`, and their `IDs` | OXT (LC documents them) | What a card, group, or stack holds, one a line | built | OBJ-47 |
| `the unicodeText`, `unicodePlainText`, `unicodeLabel`, `unicodeTitle`, `unicodeToolTip` | OXT (LC documents them) | Text as UTF-16 data, for older scripts | built | TXT-6 |
| `the randomSeed`, `the centuryCutoff` | OXT (LC documents them) | Repeatable random numbers; which century a two-digit year is in | built | RND-3, DAT-12 |
| `the closeBox`, `minimizeBox` (`collapseBox`), `maximizeBox` (`zoomBox`) | OXT (LC documents them) | A window's buttons, one at a time | built | WIN-49 |
| `the relativePoints`, `roundWidth`, `roundHeight`, `title` (the label) | OXT (LC documents them) | A graphic's points from their top left; other names | built | GRC-32, SYN-8 |
| `the visited` | OXT (LC documents it) | Whether a button was clicked | built (buttons, not text) | BTN-19 |
| `the clipsToRect`, `the boundingRect` | OXT (LC documents them) | A group that keeps to a rect | built | GRP-7 |
| `the hiliteFill`, `the hiliteBorder`, `the showHilite` | OXT (LC documents them) | How a hilited button looks | built | BTN-18 |
| `mark` (of a card) | HC 2.x, OXT | `marked` | built, as a synonym | PRP-8 |
| a chunk word as a variable (`go cd LINE`) | HC 1.0 | HyperCard reads a word by where it stands | built, in stacks with HCAddressing (OXT reserves the chunk words) | HCW-1 |
| `the long version`, `the version of <stack>` | HC 2.0 | HyperCard's version in 8 digits; a stack's five items: the versions that made, compacted, and changed it, and when | built; an imported stack keeps its versions, the date is empty | VER-5, VER-6 |
| `show all cards`, `show <n> cards`, `show marked cards` | HC 1.0 (marked cards HC 2.0); LC, OXT | Flip through cards | built, as OXT-Beyond 9.7.1 does it (`show n cards` moves n times; open and close messages sent) | SHC-1 |
| `the pattern`, `the powerKeys`, `the dragSpeed`, `the editBkgnd` (`editBackground`) | HC 1.0; LC, OXT (not `pattern`) | Paint pattern, paint shortcuts, drag speed, background editing | kept, no effect yet (powerKeys as in OXT) | SET-6 |
| `the moveSpeed`, `the typingRate`, `the syncRate`, `the repeatRate`, `the repeatDelay` | MC; LC, OXT | Move speed, type speed, redraw rate, scrollbar repeats | moveSpeed built (MOV-3), the others kept, no effect yet | SET-7 |
| `flushEvents()` | MC; LC, OXT | Drop clicks and keys not yet handled | built | EVT-24 |
| `the userModify` | HC 2.0; LC, OXT (no effect, always true) | Temporary changes to a locked stack | built, as OXT: always true | SET-6 |
| `answer program` | HC 2.0 | HyperCard: choose a program on the network to send Apple events to | built as a picker of programs on this computer: an `.app` on macOS, a program file elsewhere; its path in `it` | DLG-10 |
| `unlock screen with <variable>`, `with wipe <variable>` | HC (any word that holds a value); OXT compiles the first | An effect worked out when the script runs, without `visual effect` | built; the second only with HCAddressing | VFX-13 |
| `go <card> with visual effect <effect>` | libreXTalk only, as far as found: not in Apple's HyperCard Script Language Guide (1993), LiveCode's or OXT's dictionary, or Oracle's MediaTalk Reference; OXT-Beyond 9.7.1 doesn't compile it; SuperCard not settled | The effect and the card change in one line; elsewhere `visual effect` goes on the line before `go` | built; not used in our own stacks | VFX-14 |
| `the lockErrors`, `the colorSet` | HC IIGS (Apple's HyperTalk Help for HyperCard IIGS) | Error dialogs; IIGS color sets | to check (colorSet with IIGS colors) | |
| `push card`, `pop card` (`into`, `before`, `after` a container) | HC 1.0; LC, OXT | Keep cards on a list and go back to them in reverse order; with nothing pushed, OXT goes to the Home card, libreXTalk (no Home) gives OXT's error | built | PSH-1 to PSH-3 |
| `recent card` | HC 1.0; LC, OXT | The card shown before this one (`go recent card`, `push recent cd`) | built | PSH-4, HIS-3 |
| `show menubar`, `hide menubar` | HC 1.0; LC, OXT (macOS only) | Show or hide the menu bar | stand-ins that do nothing yet | MNU-40 |
| `send <message> to HyperCard` | HC | A command, skipping the stack's own handler of it | built, as `do` | HND-30 |
| `send <message>` (no `to`) | HC 1.0; OXT | The message to the object whose handler sends it | built | HND-31 |
| `[the] value of <expression>` | HC 1.0 | `value(x)` written as a property | built | EXP-14 |
| `the effective <property>` (any property; textFont, textSize, textStyle, textHeight, the colors, visible; chunks of fields) | MetaCard / LiveCode (the colors and text properties); OXT for every property | The value an object actually uses, inherited from its groups, card, background, and stack | built | EFF-1 to EFF-6, THM-1 |
| fonts named for their use (`(Default)`, `(Menu)`, `(Message)`, `(Styled Text)`, `(System)`, `(Text)`, `(Tooltip)`) | LC, OXT (Dictionary entries `fontNames`, `textFont`) | The system's own font for menus, buttons, fields, and so on; `(Default)` the font for the kind of control | built (fonts set by `the pseudoFonts`; sizes later) | FNT-4 |
| `the pseudoFonts` | libreXTalk (maintainer, 2026-12-24) | The fonts each font named for its use draws in, with fallbacks, rather than a list built in for each system | built | FNT-5 |
| menu shortcuts with modifiers (`Redo/^@Z`, `/command shift Z`) | LC, OXT (Dictionary entry `menu`) | Keys held with a menu item's shortcut | built, named keys too (`/F1`, `/^Left`) | MNU-41, MNU-42 |
| `save ... as "x.livecode"` (`.rev`, `.oxtstack`) | MetaCard (`.mc`), Revolution (`.rev`), LiveCode (`.livecode`) | Save a stack in the engine's binary format | built: format 8100, picked by the name | OXT-20 |
| `OnSave` (a widget's) | LiveCode Builder (LC 8) | What a widget keeps in its stack file | built for part definitions that stand in for widgets | WID-4 |
| `showPict`, `show card picture`, `hide background picture`, `show picture of` | HyperCard (named by the maintainer, 2026-12-05; first version to check in the books) | Shows or hides a card's or background's picture | built | MHC-15 |

## Controls (gaps found 2026-12-12)

From `the properties` of a new control of each kind in OXT-Beyond, less what libreXTalk already has.

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `lockLoc` | HC 2.x, OXT | `lockLocation` | built, as a synonym | PRP-8 |
| `traversalOn` | MC, LC, OXT; not in HC 2.2 to 2.4 | Whether Tab stops at a control | built | FOC-1 |
| `showFocusBorder` | LC, OXT | A ring while it has the focus | built | FOC-2 |
| `showIcon`, `hoverIcon` | LC, OXT (`showIcon` from HC 2.x) | Whether the icon shows; the icon under the pointer | built | BTN-9 |
| `iconGravity` | LC, OXT | Where the icon sits against the label | built (top, bottom, left, right) | BTN-10 |
| `family` | HC 2.x; LC, OXT | Buttons that act as one set | built | BTN-11 |
| `accelKey`, `accelMods`, `accelText` | MC, LC, OXT | A key that clicks a button | built (`accelText` stored) | BTN-12 |
| `autoComplete` (of a combo box) | libreXTalk; HTML and Windows use the word | What typing does: filter, highlight, complete, starts | built | MNU-47 |
| `menuLines` | MC, LC, OXT | Items a menu shows before it scrolls | built | BTN-13 |
| `armed`, `autoArm`, `armBorder`, `armFill` | MC, LC, OXT | A menu item's armed look | built | BTN-14 |
| `scrollbarWidth` | MC, LC, OXT | A field's scrollbar thickness | built (fields; groups planned) | FLP-1 |
| `showLines` | HC 2.x; LC, OXT | A line under each line of text | built | FLP-2 |
| `autoTab` | HC 2.x; LC, OXT | Return on the last line goes to the next field | built | FLP-3 |
| `textDirection` | LC, OXT | Which way text runs | built | FLP-4 |
| `dontSearch` | HC 2.x; LC, OXT | `find` leaves the field out | built (fields; cards and groups planned) | FLP-5 |
| `textChanged` | LC 5.5, OXT | Sent to a field after the person changes its text | built | KEY-11 |
| `subscribe`, `unsubscribe`, `publish` | libreXTalk; not in OXT's Dictionary (checked 2026-12-16) | Tells a stack once when something it shows has changed | built | PUB-1 to PUB-5 |
| `scrollbarDrag` | MC, LC, OXT; not in HC, whose scrollbars are only in fields | Sent as a slider is moved or a field scrolled | built | SLD-2, SCL-2 |
| `foregroundPixel` to `focusPixel` (`forePixel`, `backPixel`, `firstPixel` to `eighthPixel`) | MC, LC, OXT | The eight colors as numbers; OXT's dictionary describes an 8-bit color table index, OXT-Beyond gives red × 65536 + green × 256 + blue (observed 2026-12-17) | built | CLR-7 |
| `menuName` | MC, LC, OXT | A button's menu is a stack, opened as the menu: brushes, line sizes, colors | built | MNU-28 |
| `popup stack`, `pulldown stack`, `option stack` | MC, LC, OXT | Opens a stack as a menu; `at` a point, and the choice in `the result`, are libreXTalk's | built | MNU-28 |
| `cascade stack` | MC, LC, OXT | Opens a stack as a submenu | built | MNU-50 |
| `the menuButton`, `the menuObject` | MC, LC, OXT | The button that opened a stack menu | built | MNU-31 |
| `popup button` | LC, OXT | Opens a button's text as a menu from a script | built | MNU-30 |
| `tearOff` | libreXTalk, after HyperCard's tear-off Tools menu | A stack's menu can be dragged off to stay as a palette | built | MNU-29 |
| `titleWidth`, `labelWidth` | HC 2.0 (`titleWidth`); MC (`labelWidth`), LC, OXT | Room at the left of a menu button for its name | built | BTN-21 |
| `menuMouseButton` | LC, OXT | Which mouse button opens a menu button | built | BTN-22 |
| `showHilite`, `hiliteBorder`, `hiliteFill` | MC, LC, OXT | How a hilited button is drawn | built | BTN-18 |
| `firstIndent` | LC 1.0, OXT | How far in the first row of a field's lines starts, for the field or one line | built | PAR-1 to PAR-6 |
| `leftIndent`, `rightIndent`, `spaceAbove`, `spaceBelow` | LC 5.5, OXT | Indents and space of single lines of a field | built | PAR-1 to PAR-6 |
| `listStyle`, `listDepth`, `listIndent`, `listIndex` | LC 5.5, OXT | Bullets and numbers before single lines of a field | built | PAR-7 to PAR-11; the OXT Dictionary has no `listIndex` |
| `hidden`, `padding` of a line | LC 5.5, OXT | A line of a field that isn't drawn; the space inside its border | built | PAR-12; a field's `textAlign`, `borderWidth`, `borderColor`, `backgroundColor`, `tabStops`, and `dontWrap` may be a line's too |
| `threeDHilite`, `autoTab` at the last visible line | LC, OXT | More of a field's text | built | LFD-6, FLP-3 |
| `cursorMovement` | LC, OXT | Whether the arrows follow what is seen or the order of the text, where directions mix | not planned | The browser and system decide |
| `radioBehavior`, `hilitedButton`, `hilitedButtonId`, `hilitedButtonName` | LC, OXT | A group's radio buttons as one set; which is hilited | built | GRP-4, GRP-5 |
| `vScrollbar`, `hScrollbar`, `vScroll`, `hScroll` on groups | MC, LC, OXT | A scrolling group | built | SCL-3 |
| `tabGroupBehavior` | LC, OXT | Tab stops once in a group; arrows go through it | built | GRP-8 |
| `clipsToRect`, `boundingRect` | LC, OXT | A group that keeps its rect | built | GRP-7 |
| `unboundedHScroll`, `unboundedVScroll` | LC 4.6, OXT | A group scrolled past what it holds | built | GRP-9 |
| `lineInc`, `pageInc`, `thumbSize`, `showValue` | MC, LC, OXT | A scrollbar's steps, how much its thumb covers, and a scale's value in view | built | SCB-3 to SCB-5 |
| `revert`, `clear`, `seek`, `compact`, `breakpoint` | MC, LC, OXT (`compact` HC) | Go back to the saved stack; delete what is selected; move in an open file; the last two have nothing to do here | built | RVT-1, SEL-20, STR-9, CMP-2, DBG-1 |
| `the executionContexts` | LC, OXT 1.1 | The handlers running, with their lines | built | DBG-12 |
| `debugDo`, `the breakpoints`, `the debugContext`, `the traceReturn`, `the traceAbort`, `the traceStack` | MetaCard; LC 1.0 (OXT Dictionary, read 2026-12-31, has `debugDo`, `traceReturn`, and `traceStack`) | For a debugger's own scripts | built | DBG-13, DBG-14 |
| `traceBreak`, `traceDone` | MetaCard (IDE 4.1, X11; read for its design) | Messages telling a debugger that a script paused or ended | built; `trace` and `traceError` not yet | DBG-15 |
| `sheet`, `drawer` | MC 2.x, LC, OXT | A stack as a modal dialog, and as a palette | built | WIN-48 |
| `log`, `logMessage` | LC 9.5, OXT | Call the handler for notes, or none | built | LOG-1 |
| `stackFiles` | MC, LC, OXT | The files of stacks a stack's scripts name | built | STF-1 |
| `the stacks`, `the directories`, `fontSizes`, `fontStyles` | MC, LC, OXT | Files of the stacks in memory; the folders; a font's sizes and styles | built | LST-3, FLD-5, FNT-7 |
| `eventShiftKey` and the other `event...Key` functions | LC 8.1, OXT | The modifier keys when the message came | built | KEY-13 |
| `fullscreen`, `fullscreenMode` | LC, OXT | A stack that covers the screen, and how it fills it | built | WIN-50, WIN-51; Escape leaving it (WIN-52) is ours |
| `print`, `open printing`, `close printing`, `print break`, `cancel printing`, `reset printing` | HC; MC, LC, OXT | Print cards, and several as one job | built (web page, native app) | PRN-1, PRN-2, PRN-7 |
| `revXMLCreateTree` (ours: `XMLCreateTree`) and the other `revXML` functions and commands that read, search, change, and write a tree | LC (Revolution 2.0), OXT | XML documents in memory, by number and path | built | XML-1 to XML-7 |
| `revOpenDatabase` (ours: `openDatabase`) and the other `revDB` functions and commands for SQL and cursors | LC (Revolution 1.1), OXT; not in MetaCard's Guide or Oracle's MediaTalk Reference | SQL databases, by number | built for SQLite | DB-1 to DB-5 |
| `revXMLEvaluateXPath`, `revXMLDataFromXPathQuery` (ours without `rev`) | LC 6.5, OXT | Search a document by XPath | built | XML-8 |
| `revXMLValidateDTD`, `revXMLAddDTD` (ours without `rev`) | LC (Revolution 2.0), OXT | Check a document against its DTD | built | XML-9 |
| `revXMLStartTree`, `revStartXMLNode`, `revStartXMLData`, `revEndXMLNode`, `revXMLEndTree` | LC (Revolution 2.0), OXT | Messages as a document is read | built | XML-10 |
| `revXMLSetMaxEntityAmplification` | OXT-Beyond 0.2.10 | Limits what entities may stand for | not planned yet | ours is fixed at 10 MB (XML-4) |
| `open printing to pdf` | LC 4.5, OXT | Print cards into a PDF file | built, pages as pictures (web page, native app) | PRN-6 |
| `printMargins`, `printGutters`, `printScale`, `printRowsFirst`, `printCardBorders`, `printPaperSize`, `printPaperOrientation`, `printTitle` | MC, LC, OXT | How cards go on the page | built | PRN-3 |
| `systemWindow` | LC (Revolution 2.1), OXT | A window in front of every program | built | WIN-54; not yet in front of other programs on Windows and Linux |
| `liveResizing` | LC (Revolution 2.1), OXT | Whether a window shows its changes as it is resized | built | WIN-56: kept, changes nothing, as in OXT |
| `cantAbort`, `allowInterrupts`, `interrupt` | MC 1.0; LC, OXT | Keep a script from being stopped by a key; whether the person tried | built | INT-1 to INT-3 |
| `destroyStack`, `destroyWindow` | MC 1.0; LC, OXT | Take a closed stack's file out of memory; free its window | destroyStack built, destroyWindow kept with no effect | WIN-45 |
| `gradientRampEditor` (`com.livecode.widget.gradientrampeditor`), `gradientStops`, `selectedStop`, `gradientStopsChanged`, `selectedStopChanged` | LC, OXT | The Gradient Ramp Editor widget, as a scripted stand-in drawn by the page (GRE-1 to GRE-4) | built | |
| `piano` (`org.openxtalk.widget.pianowidget`), `lowOctave`, `highOctave`, `octaveCount`, `hilitedNotes`, `addHilitedNotes`, `unhiliteNotes`, `hilitedNotesRefresh`, `colorNotes`, `chordFormula`, `chordPreset`, `chordPresets`, `lockToScale`, `lockToTonicWithScale`, `naturalsColor`, `whiteKeysColor`, `accidentalsColor`, `blackKeysColor`, `clickedHiliteColor`, `noteOn`, `noteOff` | OXT (the maintainer's Piano Widget 1.3.7, an OpenXTalk extension) | A keyboard of MIDI notes that sends noteOn and noteOff, ported as a standard kind drawn by the page (PNO-1 to PNO-11) | built | |
| `playSentenceToMIDIData`, `makeSMF` | UDI's makeSMF (2002); the maintainer's General Music library | A play sentence as MIDI data, or as a file | built | PLY-14 |
| `play ... with instrument ... from soundBank ... on channel ...`, `the defaultSoundBank`, `soundBanks`, `gsInstrumentNumber` | libreXTalk (the maintainer, 2026-12-27) | Notes with a General MIDI instrument, a bank, and a channel | built (macOS and web pages; elsewhere our own voices) | PLY-15, SBK-7 |
| `playPMD`, `PerformMusicData`, `playPMD_*`, `gsInstrumentNames`, `gsPatchNumToName`, `midiNoteNumToName`, `midiNoteNameToNum` | UDI's PlayPMD; the maintainer's General Music library | Notes with an instrument, a tempo, and a bank in any order; instrument and note names | built | PLY-15, PLY-16 |
| `AVMIDIPlayerLoad`, `AVMIDIPlayerPlay`, ... | The maintainer's AVMIDIPlayer extension for OpenXTalk | macOS's MIDI player | built (macOS; no callbacks) | PLY-17 |
| `midiOutputPorts`, `midiOpenOutput`, `midiNoteOn`, `midiPoll`, `midiDecode`, ... | Seth Morrow's midixt 2 (`org.openxtalk.library.midi`), in OXT-Beyond | Live MIDI in and out | built; the callback of `midiOpenInput` is ours | MID-1 to MID-8 |
| `midiStartRecording`, `midiStopRecording`, `midiEventText`, `midiTakeToMIDIData`, `midiTakeFromMIDIData`, `midiPlayTake`, `midiStopTake`, `midiTakeIsPlaying` | libreXTalk (the maintainer, 2027-01-01) | A take of live MIDI, timed from its start, to and from a file, and played to a port | built | MID-11 to MID-15 |
| `midiPanic` | libreXTalk (the maintainer, 2027-01-01) | Silences stuck notes | built | MID-16 |
| `dataGrid`, `dgData`, `dgText`, `dgHilitedLine`, `dgProp`, `AddData`, `RefreshList`, ... | LiveCode 4 (the DataGrid) | A list of records shown by copies of a group | built | DGR-1 to DGR-21 |
| `preOpenControl`, `openControl`, `closeControl` | LiveCode | A group's card opens or closes | built | EVT-29 |
| `doubleClickInterval`, `doubleClickDelta`, `navigationArrows`, `hideConsoleWindows`, `fileType` | LiveCode | Settings of the mouse, the arrow keys, and files | built; the last two are only kept | EVT-30, KEY-16, SET-8 |
| `lock screen for visual effect in rect` | LiveCode | An effect in part of a card | built | VFX-16 |
| `fillGradient`, `strokeGradient` | LC, OXT | A graphic's gradients: arrays of settings, drawn by the page (GRD-1 to GRD-5) | built | |
| `foreGradient`, `backGradient`, `hiliteGradient`, `borderGradient`, `topGradient`, `bottomGradient`, `shadowGradient`, `focusGradient` | libreXTalk | A gradient for each color slot, where a pattern could go (GRD-1) | built (backGradient drawn; foreGradient fills field and button text) | GRD-9 |
| `dropShadow`, `innerShadow`, `outerGlow`, `innerGlow`, `colorOverlay` | LC, OXT | Graphic effects: arrays of settings, drawn as SVG filters (FX-1 to FX-5) | built | |
| `dashes`, `roundEnds` | MC, LC 1.0, OXT | Dashed lines; whether lines end round | built (graphics) | GRC-31 |
| `capStyle`, `joinStyle`, `miterLimit` | LC 3.0, OXT | How lines end and meet | built | GRC-31 |
| `ink`, `blendLevel` | MC, LC 1.0, OXT (inks from HC 2) | How an object mixes with what is under it | built (some inks kept, not drawn) | PRT-19 |
| `forePattern`, `backPattern`, `hilitePattern`, `borderPattern`, `topPattern`, `bottomPattern`, `shadowPattern`, `focusPattern`, `patterns` | MC, LC 1.0, OXT (patterns from HC) | An image drawn over and over in place of a color | built (forePattern fills field and button text, as OXT on Unix; edges, shadow, and focus not yet on images, players, and scrollbars; MetaCard's 1 to 104 in its picture pack) | PAT-1 to PAT-7 |
| `cursor`, `lockCursor`, `defaultCursor`, `hotSpot`, `xHot`, `yHot` | HC (`cursor`), MC, LC, OXT | The pointer a script shows, and the point of an image that points | built | CUR-1 to CUR-7 |
| `customKeys` (`userProperties`), `customProperties` | LiveCode 1.0 and OXT (OXT-Beyond's dictionary: "Introduced in 1.0") | The names, and the array, of the custom properties a script gave an object; set, they replace them | built (names come back lowercase) | PRP-14 |
| `customPropertySet`, `customPropertySets` | LiveCode and OXT | Named sets of custom properties, and the one in use | built 2026-12-26 (PRP-16) | OXT-Beyond 9.7.1, observed |
| `behavior` (`parentScript`) | LiveCode 3.5 (`parentScript`, OXT-Beyond's dictionary: "Introduced in 3.5"); a stack as one from 6.7.5; a behavior's behavior from 6.1 | Another object's script acting as the object's own, with `me` the object | built; binary stacks' behaviors not read yet | BHV-1 to BHV-5 |
| image animation | MC, LC, OXT (patterns from HC) | Appearance | planned | |
| `wideMargins` | HC 1.0, MC, LC, OXT | Whether a field's margins are wide | built | MRG-3 |
| `mnemonic` | MC, LC, OXT | The letter of a button that clicks it with Alt | built | BTN-24 |
| `metadata` | LC 5.5 | Text kept unseen with part of a field | built | STY-22 |
| `penWidth`, `penHeight`, `penFore`, `penBack`, `fillFore`, `fillPat`, `penPat` | SuperCard 1 (`lineSize` HC 1.0), MC, LC, OXT | A line's size and colors, and a shape's | built as synonyms | SYN-9 |
| `markerColor`, `markerFillColor` | MC, LC, OXT | The colors of a graphic's markers | built as synonyms | SYN-9 |
| `useSystemDate`, `convertOctals`, `recursionLimit`, `hidePalettes`, `raiseWindows` | MC, LC, OXT | Settings of dates, numbers, call depth, and windows | built (`raiseWindows` only kept) | DAT-14, VAL-21, HND-33, WIN-57, WIN-58 |
| `layerMode` | LC 5.0 | How the engine keeps an object's picture while it draws | built (kept, changes nothing) | PRT-20 |
| `antialiased` | LC 2.7 | Whether a graphic's edges are smooth | built | GRC-34 |
| `toolTipDelay` | MC, LC, OXT | How long the mouse rests before a tool tip | built | TIP-2 |
| `alwaysBuffer`, `constantMask`, `metal`, `externals`, `formatForPrinting`, `windowManagerPlace` | MC, LC, OXT | Rarely needed | not planned yet | |
| `dynamicPaths` | HC behavior; MC, LC, OXT property | A handler that goes to another card finds its handlers | built | DYN-1 |

## Processes and callbacks

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `open process`, `read from process`, `write to process` | MetaCard 1.0 (OXT dictionary: "Introduced in 1.0") | Run a program with pipes; read waits, or times out with `in <time>` | built in `xt`; planned in the native app | STR-3 |
| `read from socket ... with message` | LiveCode (OXT dictionary) | A background read whose data is sent to a handler | built | SCK-2 |
| `open datagram socket`, `accept datagram connections` | LiveCode (OXT dictionary) | Datagrams (UDP) | built in `xt` and the native app | SCK-6 |
| `open secure socket`, `secure socket`, `the sslCertificates` | LiveCode (OXT dictionary) | Encrypted (TLS) connections | built in `xt` and the native app | SCK-3 |
| `hostAddress`, `peerAddress`, `hostNameToAddress`, `hostAddressToName` | LiveCode (OXT dictionary) | Addresses of a socket's two ends, of a name, and the name of an address | built in `xt` and the native app | SCK-5 |
| `accept secure connections ... using certificate` | libreXTalk, 2027-01-01 | A server with encrypted connections | built in `xt` and the native app | SCK-7 |
| `the defaultNetworkInterface` | LiveCode (OXT dictionary) | Which network to use | planned | |
| `read from file/process ... with message` | libreXTalk (by analogy with sockets; not in the OXT dictionary) | One background read, sent to a handler | built in `xt` | STR-6 |
| `open process ... with callback` (or `with message`) | libreXTalk, 2026-12-13 | Output sent to a handler as it arrives, then `eof` | built in `xt` | STR-8 |

## Math and money (checked 2026-12-16)

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `abs`, `atan`, `cos`, `exp`, `exp2`, `ln`, `log2`, `max`, `min`, `random`, `round`, `sin`, `sqrt`, `tan`, `trunc` | HC 1.0 | Math functions | built | |
| `average` | HC 1.0; OX (with `avg`) | The mean of a list of numbers | built (with `avg`) | NUM-10 |
| `annuity`, `compound` | HC 1.0 | Present value of payments; growth at interest | built | NUM-11 |
| `exp1`, `ln1` | HC 1.0 | e^x - 1 and ln(1 + x), exact near 0 | built | NUM-12 |
| A list of numbers in one argument (`max(tScores)`) | HC 1.0 | Each argument may be a comma list | built | NUM-13 |
| `sum` | OX (says HC 2.2); LC | The total of a list of numbers | to check | |

## HyperTalk words OpenXION lists as HyperTalk 2.2, missing here (first pass, 2026-12-16)

Found by trying each word in `xt`; each is to be checked against the HyperCard references before it is built.

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `dial`, `the dialingTime`, `the dialingVolume`, `the dialingPort` | HC 1.0 (`dial`); OX | Dial a telephone number with tones or a modem | to check | |
| `speak <text> [with [male/female] voice [<name>]]` | HC (by 2.3, from a tutorial of the time; OX says 2.2); XCMDs before that | Speak text aloud | built | TTS-1, TTS-4 |
| `revSpeak` (ours: `speak`), `revStopSpeech`, `revIsSpeaking`, `revSpeechVoices`, `revSetSpeechVoice`, `...Speed`, `...Pitch`, `...Volume`, `revGetSpeechVolume`, `revUnloadSpeech` | LC (Revolution 2.0; the volume 2.8.1), OXT | Text to speech | built | TTS-1 to TTS-3 |
| `the speech`, `the voices` | OX (says HC 2.2) | What is spoken, and the voices | to check | |
| `revSetSpeechProvider`, `revLoadSpeech` | LC, OXT | Which speech software to use | not planned | |
| `the heapSpace` | HC (used by Apple's New Features stack, 2.4); OX says 2.2 | HyperCard's free memory in bytes | built (always the largest number) | MHC-31 |
| `show groups`, `hide groups` | HC 2 (Apple's New Features stack) | Show or hide the line under grouped text | stand-ins that do nothing yet | MHC-30 |
| `the serialPorts`, `the soundChannel` | OX (says HC 2.2) | Memory and hardware details of a Mac | to check | |
| `editBkgnd`, `editBackground`; `start editing`, `stop editing` | HC 1.0 (`editBkgnd`); MC, LC, OXT | New parts go on the background, or in a group | built, but the card's parts stay in view | EDT-1, EDT-2 |
| `is equal to`, `does not equal`, `is greater than`, `is less than`, `is more than`, `is bigger than`, `is smaller than`, `is fewer than` (and their `not` forms) | OX (says HC 2.2) | Comparisons in words | built, as `<`, `>`, `=` and their opposites; not the `isn't` forms, and dates compare as text | OPR-7 |
| `comes before`, `comes after`, `is before`, `is after` | OX (says HC 2.2) | Text ordering in words | built, as `<`, `>`, `=` and their opposites; not the `isn't` forms, and dates compare as text | OPR-7 |
| `is of`, `isa`, `are` | OX (says HC 2.2) | Type and plural comparisons | to check | |
| `one` to `ten` in arithmetic (`eight + ten`) | OX (says HC 2.2) | Number words as numbers; today they are text | to check | |

## Keys (checked 2026-12-16)

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `arrowKey`, `returnKey`, `tabKey`, `keyDown`, `returnInField` | HC 1.x (version to check); HC 2.0 (`keyDown`) | Keys outside and inside fields | built | KEY-1 to KEY-5 |
| `enterKey`, `enterInField` | HC 1.x (version to check) | The keypad's Enter | built | KEY-8 |
| `functionKey` | HC (version to check) | F1 to F15 | built | KEY-9 |
| `escapeKey` | LC, OXT | Escape | built | KEY-8 |
| `rawKeyDown`, `rawKeyUp`, `keyUp` | MC, LC, OXT | Every key, with X11 key codes; letting go | built | KEY-6, KEY-7 |
| `commandKeyDown`, `controlKeyDown`, `optionKeyDown` | HC 2.x (`commandKeyDown`, to check); LC, OXT | Keys with a modifier held | built | KEY-14 |

## Time (checked 2026-12-16)

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `the microseconds`, `the long microseconds` (`microsecond`, `microsec`, `microsecs`) | HyperXTalk; OXT-Beyond 9.7.1 (not LiveCode, no nanoseconds in any dialect found) | Microseconds since 1970; the long form keeps the clock's fraction | built | DAT-8 |
| `the english date`, `the long english date`, `the long english time` | LC, OXT (observed 2026-12-23) | The English forms, whatever the system's language | built | DAT-9 |
| `the system date`, `the system time`, `the long system time`, `convert ... to system date` | LC, OXT (observed 2026-12-23) | The person's system's own forms | built (the English forms until a host gives its own) | DAT-9 |
| `the monthNames`, `the weekdayNames` (`long`, `abbr`, `short`) | LC, OXT (observed 2026-12-23) | The names of the months and days, one a line | built (`short monthNames` to check) | DAT-10 |
| `the dateFormat` (`long`, `abbr`) | LC, OXT (observed 2026-12-23) | The pattern dates are written in | built | DAT-11 |
| `the secs`, `the sec` | OX (says HC 2.2); OXT (its functionNames, 2026-12-23) | Short for `the seconds` | built | SYN-1 |
| `the millisecs`, `the millisec`, `the millisecond` | OXT (its functionNames, 2026-12-23) | Short for `the milliseconds` | built | SYN-1 |
| `the tick` | OXT (observed 2026-12-23) | Short for `the ticks` | built | SYN-1 |
| `the long seconds`, `the long ticks`, `the long milliseconds` (`secs`, `sec`, `tick`, `millisecs`, `millisec`, `millisecond`) | OXT (observed 2026-12-23: six decimal places) | The time with its fraction | built | DAT-7, SYN-3 |
| `sec`, `secs`, `second`, `millisec`, `millisecs`, `millisecond`, `ms`, `tick` after `wait` and `send ... in` | HC 1.0 (`seconds`, `ticks`); LC, OXT (the short forms) | Units of time | built | SYN-2 |
| `microseconds` (`microsecond`, `microsec`, `microsecs`) after `wait` and `send ... in` | libreXTalk 2026, to match `the microseconds` | A unit of time | built | SYN-2 |
| `vis`, `inv`, `highlite`, `hilight`, `hilighted`, `highlited`, `botLeft`, `botRight`, `rectangle`, `num`, `thumbPos`, `lineInc`, `pageInc`, `wmPlace`, `bgBehavior`, `acceleratorKey`, `acceleratorText`, `acceleratorModifiers` | LC, OXT (its propertyNames, 2026-12-23) | Short and long forms of object properties | built (`lineInc`, `pageInc`, `wmPlace` stay unbuilt with their long forms) | SYN-4 |
| `penPat`, `explicitVars`, `preserveVars`, `editBg`, `editBkgnd`, `vcPlayer`, `cmdKey`, `ctrlKey` | LC, OXT (its propertyNames and functionNames, 2026-12-23) | Short forms of global words | built (`editBg`, `vcPlayer` stay unbuilt with their long forms) | SYN-5 |
| `the long owner`, `the short owner`, `the abbr owner` | OXT (observed 2026-12-23) | The owner's long, short, and abbreviated names; `the owner` is the abbreviated one | built | SYN-7 |
| `sum`, `median`, `variance` (`sampleVariance`, `sampVariance`), `populationVariance` (`popVariance`), `standardDeviation` (`stdDev`, `sampStdDev`, `sampleStandardDeviation`), `populationStandardDeviation` (`popStdDev`), `averageDeviation` (`avgDev`), `geometricMean`, `harmonicMean`, `arithmeticMean` | LC 1.1 to 6.1 (as OXT's dictionary dates them); OXT | Statistics of a list of numbers | built | NUM-14, SYN-6 |
| `ceiling` (`ceil`), `floor` | LC 7.1; OXT | The nearest whole number up, and down | built | NUM-14, SYN-6 |
| `colDelim`, `aud`, `ac`, `vc`, `ctl`, `stk` | not in OXT's lists (2026-12-23) | Short forms some scripts may use | to check in OXT's dictionary | |

## Scripts (2026-12-17)

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `edit script of` | HC (version to check in the books), LC, OXT | Opens an object's script in the script editor | built | IDE-6 |
| `the scriptTextFont`, `the scriptTextSize` | HC (2.x, to check in the books); OXT keeps them, deprecated, for imported stacks | The font and size of scripts in the script editor | built; also for one stack (ours) | IDE-7 |
| `the xtScriptColors`, `the xtColorScript` of a field | libreXTalk | The colors of scripts where they are edited | built | IDE-8 |
| `the xtSnippets`, `the xtCompleteFor` and `xtCompletionText` of a field | libreXTalk | Words and snippets offered as a script is typed | built | IDE-9 |

## Handlers (checked 2026-12-16)

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `@` before a parameter | OXT (Dictionary: keyword `@`, "Introduced in 1.0"); LC | Pass a variable by reference, so the handler can change it | built (copy in, copy out) | HND-16 |
| `the params` | HC; OXT (name, a space or parentheses, quoted arguments) | The handler's name and arguments | built, OXT's form | HND-22 |
| `idle` | HC 1.0 | Sent while nothing runs | built | IDL-1 |
| `the idleRate`, `the idleTicks` | LC, OXT | Time between `idle` messages | built | IDL-2 |
| `the defaultFolder` (`the folder`, `the directory`) | LC, OXT (Dictionary lists both synonyms) | The folder relative paths start from | built | FLD-1, FLD-4 |

## Forms MetaCard's IDE uses (2026-12-17)

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `delete file`, `delete folder` | MC, LC, OXT | Delete a file, or an empty folder; a failure goes to the result | built (the `xt` program) | URL-9 |
| `sysError`, `sysError()` | MetaCard 1, LC, OXT | The system's error number from the last file request | built (`xt`; 0 in a page) | SYS-1 |
| `specialFolderPath("xtVFS")` | libreXTalk | Where the page's own file store is: `/` in a browser, `/xtVFS` in the native apps | built | VFS-2 |
| `copy <chunk>`, `cut <chunk>` | MC, LC, OXT | A chunk's text to the clipboard; `cut` deletes it | built | CPY-12 |
| `markerPoints`, `markerDrawn`, `markerFilled`, `markerLineSize` | MC, LC 1.0, OXT | Shapes at a polygon's or curve's points | built | GRC-15 |
| `inv` for `invisible` | MC (its IDE), OXT | `go inv stack "x"` | built | GO-2 |
| `of of` | MC (its IDE), OXT (observed 2026-12-17) | Read as one `of` | built | CHK-19 |
| `char x theBits` (no `of`) | OXT (observed 2026-12-23) | A chunk of the name after it | built | CHK-20 |
| `ac`, `vc` | OXT (observed 2026-12-23) | Short for audioClip and videoClip | built (play, stop playing) | SND-7 |
| `post ... to url`, `delete url`, `the httpHeaders` | LC 1.0 (OXT Dictionary, read 2026-12-31) | Send to a web address, delete there, headers for each request | built | URL-13, URL-14 |
| `load url`, `unload url`, `the cachedURLs`, `the URLStatus` | LC 1.0 (OXT Dictionary, read 2026-12-31) | Fetch in the background and keep what came | built | URL-17, URL-18 |
| `libURLDownloadToFile`, `libURLftpUpload`, `libURLftpUploadFile`, `libURLSetStatusCallback`, `libURLErrorData`, `libURLLastRHHeaders`, `libURLLastHTTPHeaders` (ours: without `lib`) | LC 1.1 to 2.0 (OXT Dictionary, read 2026-12-31) | The Internet library's own words | built | URL-18 to URL-20 |
| The other `libURL` commands (`libURLSetFTPMode`, `libURLSetSSLVerification`, `libURLMultipartFormData`, ...) | LC 1.1 to 2.9 (OXT Dictionary) | Settings and tools of the Internet library | planned | |
| `load extension`, `unload extension` | LiveCode 8 (OXT Dictionary, read 2026-12-22) | Load or unload an extension | built (script libraries, package folders and .xtpkg, extension folders and .lce; never .lcm) | PKG-16, PKG-17, PKG-18 |
| `load package`, `unload package`, `the loadedPackages`, `packageInfo` | libreXTalk | The package manager's own words | built | PKG-11 |
| `the effective filename` | LiveCode (OXT Dictionary) | A stack's file, or its main stack's | built | PKG-5 |
| a second bare `else` | MC (its IDE), OXT (observed 2026-12-17) | Skipped; its block joins the first `else` | built | CTL-22 |
| `send <message>, <value>, ...` | MC (its IDE), OXT (observed 2026-12-17) | More parameters after commas | built | HND-23 |
| `windowShape` | MC, LC, OXT | A stack's window takes an image's shape | partial: not the Mac app's separate windows | WIN-55 |
| `the mode` as a number | MC, LC 1.0, OXT | 0 closed to 13 drawer | built (0 to 9) | WIN-2 |
| `controlAtLoc`, `controlAtScreenLoc` | LC 6.0, OXT | The control at a point | built | WIN-39 |
| `globalLoc`, `localLoc` | MC, LC, OXT | Window points to screen points and back | built | WIN-39 |
| `export <image> to file\|<container> as <format>` | MC 1.0, LC, OXT | An image as a picture file | built (PNG, JPEG, GIF, BMP, paint; no masks or metadata yet) | IMG-5 |
| `export ... with standard\|optimized\|<n> color palette`, `with palette <colors>` | LC 4.5, OXT | Fewer colors | built (no dithering) | IMG-12 |
| `the JPEGQuality` | MC, LC, OXT | Of JPEG files made | built | IMG-5 |
| `the colors` of an image | MC 1.0, LC, OXT | The color table of its picture | built | IMG-14 |
| `currentFrame`, `frameCount`, `repeatCount`, `palindromeFrames` | MC 1.0, LC, OXT | The frames of an animated GIF in an image, and how it plays | built | IMG-15 |
| `frameDurations`, `playRate` of an image | OXT-Beyond 0.2.8-dp.2 | How long each frame of a GIF shows, and how fast it plays | built | IMG-21 |
| `the text of frame n of <image>`, also `imageData`, `alphaData`, `maskData` | libreXTalk | One frame of an animated GIF | built | IMG-20 |
| `resizeQuality` | LC 2.5.1, OXT | How an image is drawn at another size | built | IMG-16 |
| `followColors` of an image | libreXTalk | A black and white picture drawn in its object's colors | built | TWO-1 |
| `centerRect` | LC 6.7, OXT | The part of an image that stretches | built | IMG-18 |
| `angle` of an image | MC, LC, OXT | Shows an image turned, its pixels unchanged | built | IMG-19 |
| `paintCompression` of an image, `dontDither` | MC 1.x, LC, OXT | The format of its picture; whether to dither on 256-color screens | built (dontDither does nothing) | IMG-17 |
| `import paint from file` | MC 1.0, LC, OXT | A new image from a picture file | built (no mask file; PICT files too, kept as PNG) | IMG-6, IMG-22 |
| `import audioClip from file`, `import videoClip from file` | MC 1.0, LC, OXT | A sound or movie file kept in a new audioClip or videoClip | built (AIFF and AU become WAV; not saved in OXT's format yet) | MED-1, MED-2 |
| `embed <object> [from file]`, `reference <object> from file` | libreXTalk (2026-12-30) | Keeps an image's or a clip's file in the stack, or links to it | built | MED-7, MED-8 |
| `prepare image [file]` | LC 6.0, OXT | Decodes a picture early | built (checks only; the page decodes) | IMG-7 |
| `resolve image [id] ... relative to` | LC 6.5, OXT | The image an icon id means | built | IMG-8 |
| `start using font file <path> [globally]`, `stop using font file`, `the fontFilesInUse` | LC 6.5, OXT | Use the fonts of a font file without installing it | built; `globally` is for this program only | FNT-8, FNT-9 |
| `embed font file <path> [in <stack>]`, `remove font file <name> [from <stack>]` | libreXTalk (2027-01-01) | Keeps a font in the stack, in use while it is open | built | FNT-10 |
| `crop <image> to <rect>` | MC 2.0, LC, OXT | Cuts an image, or adds clear pixels around it | built | IMG-9 |
| `flip [<image>] horizontal\|vertical` | MC 1.1, LC, OXT | Turns an image over | built; with no image named, turns what the select tool or the lasso chose | IMG-10, PNT-21 |
| `rotate [<image>] by <degrees>` | MC 1.1, LC, OXT | Turns an image | built; with no image named, turns what the select tool or the lasso chose | IMG-11, PNT-21 |
| `export snapshot ... to <variable>` | LC, OXT | A picture of an object, as PNG data | built (SNP-1); not of the screen | |
| `import snapshot from <object>` | LC, OXT | A picture of an object in a new image | built (SNP-2); not of the screen | |
| `iconFamilies`, `iconNames`, `iconNamesForFamily`, `getCurrentIconFamily`, `setCurrentIconFamily`, `addIconFamily`, `iconSVGPathFromName`, `iconCodepointFromName` | LC, OXT (their SVG icon library; observed in OXT-Beyond 2026-12-17) | SVG icon families | built | SVI-1, SVI-2, SVI-4 |
| `loadIconSetFromTSVFile`, `loadAllIconSets`, `loadOXTIcons` | OXT (the maintainer's libSVGIcons) | Icon families from files | built | SVI-2, SVI-3 |
| menu item marks `!r`, `!u`, `\(`, `//` | LiveCode, OXT (and MetaCard's menus) | radio diamond, plain characters | built | MNU-36 |
| `messages` (in `part ... end part`), `xtMessages` | libreXTalk | The messages a kind of object receives | built | PRT-16 |
| `disabled` (opposite of `enabled`), `altId` | LC, OXT | The base properties every control has | built | PRT-17 |
| `shadow`, `shadowOffset` (flat shadow), `opaque`, `showBorder`, `threeD` defaults | MetaCard, LC, OXT | Each kind's look, linked to its style | built | PRT-18 |
| `filled`, `showFill` (of a graphic) | HyperCard 2 (global), MetaCard, LC, OXT | A graphic's filled is its opaque; the global one is the paint tools' | built | GRC-16 |

## Externals that came with HyperCard (2026-12-24)

HyperCard's own externals (XCMDs and XFCNs), which stacks call by name; libreXTalk never runs an external, so the ones it knows get stand-ins (MHC-24).

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `addColor` | HyperCard 2.x (Color Tools; forms seen in HyperGASP Tour 2.4 and ColorPaint EMaker 1.1) | Paints a card's or background's colors, from its `HCcd` and `HCbg` resources | built (a stand-in that does nothing: the colors are imported, MHC-22) | MHC-24 |

## Chunks (checked 2026-12-23)

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `word` with quotes | MC, LC, OXT (observed in OXT-Beyond 2026-12-23) | A quoted string is one word, quotes kept; HyperCard 1.0's words are split by spaces only | built | CHK-21 |
| `trueWord` | LC 7.0 (as remembered; check) | A word by the Unicode word rules, without punctuation | built | CHK-22 |
| `segment` | LC 7.0 (as remembered; check) | Text between spaces, tabs, and returns; the same as `word` in every case tried | built | CHK-23 |
| `sentence` | LC 7.0 (as remembered; check) | A sentence by the Unicode sentence rules, with its trailing spaces | built | CHK-24 |
| `paragraph` | LC 7.0 (as remembered; check) | The text between returns | built | CHK-25 |
| `trueWordOffset`, `segmentOffset`, `sentenceOffset`, `paragraphOffset`, `tokenOffset` | LC 7.0 (as remembered; check), OXT | The number of the first such chunk that contains a text | built | CHK-26 |
| `charOffset`, `wholeWordMatches` | none (not in OXT-Beyond, 2026-12-23) | — | not planned: no dialect has them | CHK-26 |

## Text encodings (checked 2026-12-23)

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `textEncode`/`textDecode` with `MacRoman`, `Native`, `ASCII` | LiveCode 7.0 (observed in OXT-Beyond 2026-12-23) | The classic Mac set; the platform's own set (MacRoman on a Mac); ASCII, read like Native and written with `?` | built | UNI-3, UNI-5, UNI-6 |
| `textEncode`/`textDecode` with `CP1252` | LiveCode 7.0's dictionary (an error in OXT-Beyond on a Mac) | Windows Latin 1 | built | UNI-3 |
| `macToISO`, `isoToMac` | MetaCard; LiveCode 1.0 | Mac text to the characters it means, and back to MacRoman bytes | built | UNI-7 |
| `numToNativeChar`, `nativeCharToNum` | LiveCode 7.0 | A byte and its character in the platform's native set | built | UNI-8 |
| `uniEncode`, `uniDecode` | MetaCard; LiveCode 1.0, deprecated in 7.0 | Single-byte text to UTF-16 bytes and back, with a language | built (English, Roman, UTF8, Unicode; not the Asian and other sets) | UNI-9 |
| `macintosh`, `Mac`, `x-mac-roman` as encoding names | — | Errors in OXT-Beyond | not planned (OXT refuses them) | UNI-3 |

## Compared with OXT-Beyond's lists, 2026-12-25

| Word | First seen in | What it does | libreXTalk | Rule |
|---|---|---|---|---|
| `matchText`, `matchChunk`, `replaceText` | MC; LC 1.0 | Regular expressions: test, find, replace | built | REX-1 to REX-3 |
| `filter ... regex pattern` | LC 6.1 | Keep the lines or items a regular expression matches | built | REX-4 |
| `merge` | LC 1.1 | Fill in `[[expressions]]` and `<?scripts?>` in a text | built | MRG-1 |
| `matrixMultiply`, `transpose`, `extents`, `vectorDotProduct` | LC 1.1 (the first two); OXT | Matrices kept in arrays | built | ARR-20 |
| `union`, `intersect`; `difference`, `symmetric difference` | LC 1.1; LC 9.0 | Combine arrays by their keys | built | ARR-21 |
| `md5Digest`, `sha1Digest`; `messageDigest` | OXT; LC 9.0 | Digests of data | built | DIG-1 |
| `randomBytes` | OXT | Secure random bytes | built | RND-1 |
| `uuid` | LC 6.1 | Unique identifiers | built | RND-2 |
| `asin`, `acos`, `atan2`, `statRound` | OXT | Angles, and rounding halves to even | built | NUM-15 |
| `byteOffset`, `codepointOffset`, `codeunitOffset` | OXT | Places in bytes and Unicode units | built | TXT-5 |
| `within`, `intersect` (functions) | LC 1.0 | Is a point on an object; do two overlap | built (rects only) | GEO-7 |
| `hilite`, `unhilite` (commands) | OXT | Hilite a button | built | BTN-17 |
| `localNames`, `variableNames`, `globalNames`; `constantNames` | LC 1.0 (`variableNames`); LC 2.0 (`constantNames`) | Lists of names | built | LST-1, LST-2 |
| `zero` to `ten`, `infinity`, `scrollbarFactor`, `endOfFile` | OXT | Constants | built | CST-2 |
| `go back [n [cards]]`, `go forth`, `go forward`, `go backward` | HC; LC, OXT | Move among the cards visited | built | HIS-2 |
| `go start [card]`, `go finish [card]` | LC, OXT | The oldest and newest cards visited that are kept | built | HIS-3 |
| `the recentCards`, `the recentNames` (`backlist`), `of <stack>` | LC, OXT | The cards visited, newest first; 32 at most | built | HIS-4, HIS-5 |
| `lock moves`, `the lockMoves` | LC, OXT | `move` waits, so several start together | built | LCK-5 |
| `lock recent`, `the lockRecent` | HC; LC, OXT | Cards shown stay out of the cards visited | built | LCK-6 |
| `lock menus`, `the lockMenus` | LC, OXT | The menu bar isn't redrawn while menus change | built | LCK-7 |
| `lock error dialogs`, `the lockErrorDialogs`, `errorDialog` | HC 2.x; LC, OXT | Uncaught errors go to a script | built | LCK-8 |
| `lock colorMap`, `the lockColorMap` | LC, OXT | Kept a 256-color screen's table; no effect today | built (remembered) | LCK-9 |
| `rename [file \| folder \| directory] <path> to <new path>` | MetaCard / LiveCode 1.0 | Gives a file or folder a new name or place | built | SYS-2 |
| `the tempName`, `tempName()` | LiveCode 1.0 | A path for a temporary file | built | SYS-4 |
| `the diskSpace`, `diskSpace()` | LiveCode 1.0 | Bytes free on the defaultFolder's disk | built | SYS-5 |
| `the volumes`, `the drives` | LiveCode 1.0 | The disks' names | built | SYS-6 |
| `the machine` | LiveCode 1.0 | The computer's model | built | SYS-7 |
| `the hostName` | LiveCode 1.0 | The computer's name | built | SYS-7 |
| `the processID`, `the openProcessIDs` | LiveCode 1.0 | Process numbers | built | SYS-8 |
| `the commandName`, `the commandArguments` | LiveCode 7.1 | How the program was started | built | SYS-9 |
| `$PATH`, `$HOME`, ...; `$0`, `$1`, ... | MetaCard 1.0 (OXT Dictionary: 1.0) | Environment variables and the command line, as global variables | built | ENV-1 to ENV-3 |
| `applicationPath`, `appPath`; `the applicationPaths` | OpenXION 1.0 | The path of a program by its name; where to look | built | ENV-5, ENV-6 |
| `programPath`, `progPath`, `programPaths` | OpenXION 1.0 | Other names for these | not planned | maintainer, 2026-12-27 |
| `applicationFile`, `documentPath`, `documentFile`, `appOrDocPath`, `the documentPaths` | OpenXION 1.0 | The same as a file, or for documents | not planned yet | |
| `relayer` | LC 6.0 | Move a control beside another, or to the front or back of a card or group | built | LYR-1 |
| `filter keys of`, `filter elements of` | LC 8.1 | Keep an array's elements by key or value | built | FLT-2 |
| `filter ... where` | LC 9.5 | Keep what passes a test on `each` | built | FLT-3 |
| `codeunit` | LC 7.0 | A UTF-16 unit of text | partial | CHK-28 |
| `arrayEncode`, `arrayDecode` | LC 3.5 | An array as bytes, and back | built | ARR-22, ARR-23 |
| `selectedButton` | HC 2.x | The hilited button of a family | built | SEL-18 |
| `selectedImage` | MC 2.0 | The image the select tool chose in | built | SEL-19 |
| `selectedLines`, `hilitedText`, `topWindow` | OXT (not in its Dictionary) | Other names of `selectedLine`, `selectedText`, `topStack` | built | SEL-17, WIN-47 |
| `selectedLoc`, `foundLoc` | MC 1.0 | Where the selection and the found text are | built | SEL-21 |
| `mouseColor` | MC 1.0 | The color under the pointer | built | EVT-26 |
| `formattedText` | MC 1.0 | A field's text as it wraps | built | TXT-9; a chunk's not yet |
