## 5. Architecture (continued)

### 5.24 Menus (maintainer's direction, 2026-11-28; design, not built)

Two models, one set of menus underneath. Both are as remembered from LiveCode's and HyperTalk's documentation; check every name and rule against OXT's documentation and the HyperTalk references (CLEANROOM.md) before building.

**Built (2026-11-28): LiveCode-style menus (MNU-1 to MNU-4).**
`menus.rs` parses a menu button's text with the item markup below (separators, `(` disabled, `!c`/`!n` checks, `/X` shortcuts, `&` mnemonics, tab-indented submenus) into items with a line number and a `parent|child` path (MNU-1).
**Radio marks and escapes (MNU-36, 2026-12-17):** `!r` gives an item a diamond and `!u` none (a radio item, drawn with a diamond, `menuitemradio`; the Mac app's native menus show a check); the `(` and `!` marks are read before or after a submenu item's tabs (OXT's guide puts them before, as MetaCard's Text and Window menus do), and a line changed by a command keeps them where they were, before the tabs when it had none; `\(`, `//`, and `&&` are plain characters. Source: OXT-Beyond's guide "Programming a User Interface" (Ticks, Dashes & Checks in Menus). Its "a `(` anywhere in a line disables the item" is to be checked in OXT before it is built.
Buttons gain `menuMode` (default `pulldown`) and `menuHistory` (MNU-2); stacks gain `menubar`.
`Interpreter::choose_menu_item(ref, choice)` takes a line number, path, or label, refuses separators and disabled items, sets `the menuHistory` (and the `label` of an `option` or `comboBox` menu), and sends `menuPick <path>` through the message path (MNU-3).
The view gives each menu button its parsed `menu`, and each window its `menubar` (the buttons of the group the stack's `menubar` names, which is then not drawn on the card) (MNU-4).
The page draws pulldown and popup menu buttons, option and comboBox buttons showing their choice, tabbed buttons as tabs, and each window's menubar under its title bar; menus open as floating lists with submenus, checks, and shortcut hints, close on Escape or a click outside, move with the arrow keys, and use ARIA menu roles.
WebAssembly export `xt_menu`; `XtEngine.chooseMenuItem`.
**Built (2026-11-28): HyperCard's menu syntax (MNU-5 to MNU-9)** on the same menu buttons.
`create menu "x"` adds a menu button to the current stack's menubar group, making the group (named `Menubar`, in the current card's background, so every card shares it) and setting the stack's `menubar` when there is none; `delete menu "x"`, `delete menuItem <n or label> of menu "x"` (MNU-5).
`put <items> into|before|after menu "x" [with menuMessages <messages>]` (items and messages are comma- or line-separated) and `put <item> into menuItem <n or label> of menu "x"` (MNU-6).
`enable`/`disable menu "x"` (its `enabled`) and `enable`/`disable menuItem ... of menu "x"` (the `(` markup) (MNU-7).
Menu messages are kept per item in the button's `menuMessages` custom property, one line per item, so they are saved with the stack.
**Choosing an item** (a click or `doMenu`) sends, in order of preference: the item's menu message (first word the message, the rest its parameters) to the current card; else `menuPick <path>` to the button if a handler on its path takes it; else `doMenu <item>, <menu>` to the current card (MNU-8).
`doMenu "item" [, "menu"]` chooses by label from the named menu or any menu; a disabled item or one no menu has sends only the `doMenu` message, so a stack's own `on doMenu` handler can implement it (MNU-9).
`the menus` lists the menubar's menus.
**Built (2026-12-09), menus look as on desktops (MNU-21, maintainer):** a menubar's titles, the screen's and a window's, are plain rectangles the height of the bar, highlighted square; a pulldown menu button on a card is drawn the same way, flat, with no arrow until MNU-49, so a row of them reads as a desktop menubar; option, comboBox, and cascade buttons keep their arrows (MNU-15).
**The Edit menu (MNU-24, maintainer, 2026-12-12):** the IDE's Edit menu has Undo, Redo, Cut, Copy, Paste, Clear, Select All, and Deselect All.
**Duplicate (MNU-25, maintainer, 2026-12-13):** Edit > Duplicate, Command-D (Control-D elsewhere), clones each selected object while the Pointer tool is chosen; it does nothing to text.
**Duplicating the card (MNU-26, maintainer, 2026-12-13):** with nothing selected, Duplicate asks "Duplicate this card?" and clones the topStack's current card; if the stack's `cantModify` is true it does nothing and doesn't ask.
**Menus stay in the window (MNU-27, 2026-12-17):** a menu with no room below its button opens above it; any other moves as far as it must, and one taller than the window scrolls. A menu button redrawn between the press and the release (leaving a field can do that) still opens.
**Scrolling menus stay at their button (MNU-38, maintainer, 2026-12-22: they opened far from it):** a menu opens below its button (or at its click, or beside its item) if it fits there, else above if it fits there, else on the side with more room, scrolling within it; it never moves away from what opened it.
**Stacks as menus (MNU-28, maintainer, 2026-12-16):** for pickers of brushes, line sizes, and colors, as in MetaCard and OpenXTalk.
  A menu button whose `menuName` names a stack opens it by its `menuMode`: below the button, over it (`option`), or at the mouse (`popup`); `popup stack`, `pulldown stack`, and `option stack`, with `at <point>`, do so from a script, which waits and gets the choice in `the result`.
  A click on a button, image, or graphic there chooses it: the menu closes, the item gets `mouseUp`, and the opening button `menuPick` with the item's label or name, or `mouseUp` if nothing handles `menuPick` (MetaCard's way); an `option` button shows the choice.
  Fields, scrollbars, and buttons with menus of their own are used in place; Escape or a press elsewhere closes it, choosing nothing.
  Such a stack has no frame and is never the topStack; in the Mac app it has a borderless window.
  The placing and the choice are library handlers (`menus.xt`: `xtOpenMenu`, `xtPlaceMenu`, `xtMenuPicked`), each called once; nothing polls.
**A stack as a submenu (MNU-50, 2026-12-26):** `cascade stack`, and a menu button whose `menuMode` is `cascade` and `menuName` a stack, open it at the button's right, or its left where there is no room.
**Tearing a menu off (MNU-29, maintainer, 2026-12-16):** HyperCard's Tools menu did this; a stack whose `tearOff` is true has a strip at its top, and dragged by it stays open as a palette, whose items still report to the button.
  The menus of the system's own menu bar can't be torn off: macOS no longer offers it.
  Only a stack menu opened by a button or a script can have the strip, and only if its stack asks for it; the menus of any menubar are lists of text and can't be torn off, on every platform, so a stack works the same everywhere (maintainer, 2026-12-16).
**Which button opened it (MNU-31, maintainer, 2026-12-16):** `the menuButton` (`the menuObject`) is the name of the button that opened the last stack menu, set before that menu's opening messages.
**The system's own context menus (MNU-32, maintainer, 2026-12-16):** in the Mac app, the objects' menu and `popup button` open as an `NSMenu` (`popups` in `xtNativeApp`, op `popupMenu`, `MenuBar::popup`), which may reach past the stack's window and scrolls when it is longer than the screen; drawn in a small stack's window, the menu was cut to that window.
  A choice comes back as one from the menu bar does.
  `muda` opens a menu only through an `unsafe` call, so the menu is made in a menu bar, taken out with AppKit's safe calls, and the old bar put back.
  So do the menus of menu buttons and of a menubar drawn in a window (maintainer, 2026-12-16); `menuLines` (BTN-13) has no part in them, as they may be as long as the screen.
  Elsewhere the page still draws them, scrolling within the window (MNU-27).
**Edit for objects in the Mac app (MNU-34, maintainer, 2026-12-16):** AppKit's own Copy, Paste, and so on act only on text, so in the app with a window for each stack they did nothing to objects.
While a window is being edited and no field has the keyboard, the page marks the Edit menu `objects`, and the app makes those items the menu's own (`xtEditMenu`); it follows the tool and the focus.
**Scroll arrows (MNU-33, maintainer, 2026-12-16):** a drawn menu with more items than it shows has an arrow at the edge there are more past, which scrolls it while the mouse is on it; its scroll bar is hidden, and the keys keep the chosen item clear of the arrows.
An arrow scrolls once the mouse moves on it, not when it comes up under a mouse that is still (2026-12-16): the keys bring one back there.
**Sliders (SLD-1, SLD-2, maintainer, 2026-12-16):** drawn as today's systems draw theirs, a thin track filled to a round thumb, in the accent color (the theme's focusColor) unless the slider sets a `hiliteColor`.
  Dragging sends `scrollbarDrag` with the value as it moves, one at a time, only if something hears it; the page follows the pointer itself, so a redraw during the drag doesn't end it.
  In the Mac app the items named Cut, Copy, Paste, Clear (or Delete), and Select All in a stack's Edit menu are AppKit's own (muda's predefined items): the system does them in whatever has the keyboard focus, a field in any window included, with the standard keys, and the stack doesn't hear them; the app's own fallback Edit menu has them too.
  In a web page, and the one-window IDE, the Menubar stack calls `xtEditMenu` (ide.xt): with the Pointer tool they act on the selected objects, Select All taking the visible controls on the card the topStack shows (maintainer, 2026-12-12); otherwise on the selected text.
  Deselect All is `select empty`.

**Built (2026-12-05): HyperCard forms from real stacks (MNU-17 to MNU-20).**
`doMenu` takes an item's name in plain words, up to the end of the line, a comma, or `else`, when they don't read as one expression: `doMenu Copy Button`, `doMenu quit HyperCard`; in a `doMenu` statement a word may end in dots, `doMenu Find...`; a named menu the menubar lacks (HyperCard's own Edit, say) is like an item no menu has: only the `doMenu` message is sent (MNU-17).
`with menuMsg` (and `menuMsgs`, `menuMessage`) for `with menuMessages` (MNU-18).
`there is [not] a menu "x"`, `there is no menu "x"`, and `there is a menuItem <n or label> in|of menu "x"` ask about the menubar's menus only (MNU-19).
`menu "x"` as a value (with a string after `menu`, so a variable named `menu` still reads) is its items, one per line, as the button's text; an error when there is no such menu (MNU-20).
HyperCard's own menus (File, Edit, Go, Font, ...) don't exist unless a stack or the page makes them, so `there is a menu "Edit"` is false.
The words stay contextual (`enable`, `doMenu`, and the rest are commands only in these forms).
**Built (2026-11-28), menu polish (MNU-10 to MNU-13):** properties of one item, read and set as in HyperCard: `the checkMark`, `enabled`, `commandChar` (also `cmdChar`), `name` (also `label`, `text`), and `menuMessage of menuItem <n or label> of menu "x"`; they rewrite that item's line of markup (`menus::LineParts`), so the LiveCode view of the same menu agrees; a bad value (not true or false, a commandChar of more than one character) is an error and changes nothing; unchecking a check item leaves it a check item (`!n`) (MNU-10).
`the number of menuItems of menu "x"` (MNU-11).
Setting `the menuHistory` of a menu button chooses that line as LiveCode does: the label follows for option and comboBox menus, and `menuPick` is sent if handled (MNU-12).
While messages are locked, no `menuPick` is sent (fixed 2026-12-17), so a script can show a choice without acting on it.
In the page, Command (macOS) or Control plus an item's shortcut letter chooses it from the front window's menubar, or else the screen's (MNU-16; but Cut, Copy, Paste, Select All, and Undo stay the browser's while text has the focus) (`findShortcut` in `backend.mjs`), except while typing in the script editor (MNU-13).
**Modifiers (MNU-41, maintainer, 2026-12-24, the forms from OXT-Beyond 9.7.1's Dictionary entry `menu`):** a shortcut may hold other keys: marks before the key, `^` Command, `@` Shift, `#` Option, `%` Control (`Redo/^@Z`), or words, `command`/`cmd`, `control`/`ctrl`, `option`/`opt`/`alt`, `shift`, with a space before the key; a plain `/Z` is Command alone, and modifiers given are all that is held, so Shift-Command-Z is `/^@Z`.
An item matches only with exactly its keys held; off a Mac, Command and Control are both the Control key, as in OXT. On a Mac, Control without Command still chooses a Command item when no item asks for Control, as before. A shortcut is no part of an item's name: `doMenu`, `menuPick`, and `the name of menuItem` use the label alone. The page shows them as the Mac's symbols (⌃⌥⇧⌘) or as `Ctrl+Alt+Shift+Z`; the native app gives the system `CmdOrCtrl+Shift+Z`. With Option or Shift held, the key's own letter counts (`KeyboardEvent.code`), not the character it types. Setting `the commandChar` changes the key and keeps the rest. Written back, modifiers are marks. **Named keys (MNU-42, 2026-12-24, OXT-Beyond 9.7.1's Dictionary entry `menu`):** a shortcut's key may be `F1` to `F15`, `Left`, `Up`, `Right`, `Down`, `Backspace`, `Delete`, `Tab`, `Space`, `Return`, `Enter`, `Home`, `End`, `Escape`, `PgUp`, `PgDown`, or `Insert`, in any case, written back as OXT writes them; alone it has no modifiers (a character alone has Command), and with marks or words those.
On the page, a key event's names become OXT's (`ArrowLeft` is `Left`, `PageDown` `PgDown`, the keypad's Enter `Enter` and the main one `Return`); without Command or Control only a named key is a shortcut, and while text is typed only an F key, so the field keeps its editing keys; a named key a menu item has is the item's, not sent to the card as `arrowKey` or `functionKey`. A Mac shows the system's glyphs (⌘←, ⇟); elsewhere `Ctrl+PgDown`. The native app gives the system its names (`ArrowLeft`, `PageDown`, `NumpadEnter`).
`the commandChar` may be set to a named key.
The IDE's shortcuts (maintainer, 2026-12-24): Undo Command-Z, Redo Shift-Command-Z, Cut, Copy, Paste, Duplicate, Select All as before, Tools Palette Command-T, Message Box Command-M; Control instead of Command on Windows and Linux. In a browser tab, keys the browser keeps for itself (such as Command-T and Command-N) stay the browser's.
Not yet: `markChar`, `textStyle`, the standard library's default `doMenu` items, and finding the background's menubar group with a plain `group "Menubar"` (lookup, see section 8).
(A plain `group "Menubar"` now finds the background's menubar group, OBJ-17.)
Also not yet for LiveCode menus: mnemonics (Alt plus the letter), and shortcuts for menu buttons on the card.
**Combo boxes are typed in (MNU-43, maintainer, 2026-12-26):** a `comboBox` button is a text field with an arrow button at its end, so it no longer looks like an option menu.
Its text is the button's `label`; it starts empty, not with its first item, and is never set back to one.
Typing shows the items that contain what was typed (our own addition); the arrow and the Down key show them all; Return chooses the item typed in full, and other text stays without a `menuPick`.
**The best match is highlighted (MNU-46, maintainer, 2026-12-26):** while typing, the item typed in full, else the first that starts with the text, else the first that contains it; Return chooses it, and Escape first keeps the text as typed.
**What typing does is a choice (MNU-47, maintainer, 2026-12-26):** the button's `autoComplete`, any of `filter`, `highlight`, `complete`, and `starts`, `filter,highlight` at first; OXT has no such property.
Going into the list doesn't leave the combo box, so `closeField` or `exitField` is sent only when the person goes elsewhere.
The button gets a field's messages (`openField`, `closeField`, `exitField`, `keyDown`, `returnInField`, `textChanged`), as OpenXTalk's dictionary says.
Provisional: what OXT itself sends for Return and for typed text that is no item isn't observed yet.
**Return chooses the item with the focus (MNU-44, 2026-12-26):** in any open menu; the card's `returnKey` used to take the key.
**Option menus open over their setting (MNU-45, maintainer, 2026-12-26):** an `option` button shows its choice with small arrows up and down at its end, and its menu opens over it with the `menuHistory`'s item under the pointer, so the person goes up or down from there.
**The system's menu bar is filled as the windows change (MNU-52, maintainer, 2026-12-31: the app's Windows menu had only Gather All Windows):** it opens without telling the page, so no menu gets `mouseDown` (MNU-23); the page sends `xtFillMenu` to each menu of the defaultMenubar that handles it when the windows, their order, or their names change, and after an item is chosen. A stack's own menus that fill on `mouseDown` still don't in the system's bar.
**A picked item is found by its name first (MNU-51, 2026-12-31):** in a menu whose items are numbers, such as the Text palette's sizes, 9 was taken as the ninth item (20) and 24 as none; a line number is tried only when no item has that name.
The system's own menus say which line was picked, so the native app chooses by line only (`choose_menu_line`): read as a name, line 9 of the sizes (20) had become the item 9.
**Option menus have rounded corners (MNU-48, maintainer, 2026-12-26):** as an ordinary button's, 6 pixels; popup, cascade, and combo box buttons stay rectangles (BTN-15).
**Pulldown buttons are rounded buttons with a triangle (MNU-49, maintainer, 2026-12-26):** a `pulldown` button on a card has an ordinary button's face and 6-pixel corners, with a triangle pointing down at its end, as Apple's pull-down lists do; with `showBorder` false or `borderWidth` 0 it is flat with no triangle, like a menubar's title (MNU-21), as observed in OXT-Beyond 9.7.1 on macOS; in a button too narrow for both, the label wins.
**Search fields (SCH-1, maintainer, 2026-12-26):** `searchField` is a library part (`org.librextalk.part.searchfield`) that extends button: a combo box with round ends, an icon before the text, and no arrow; the Down arrow key shows the whole list; it is in the Tools palette.
**A search field's icon (SCH-2, maintainer, 2026-12-26):** its `iconPath`, SVG path data, a magnifier of our own drawing at first; empty, or a path that can't be read, shows none; the engine sends the path's box as `pathBox`.
**Clearing a search field (SCH-3, 2026-12-26):** a button at its end, shown while it has text, empties it as the person would, so the script gets `textChanged`.
OpenXTalk's dictionary says both: an option menu designates a state, and the menuHistory "determines which menu item is under the mouse pointer".
Near an edge of the window the menu goes as far as it can; one that scrolls (`menuLines`) is scrolled to the item.
In the Mac app the system's own menu does it (`over` in `popupMenu`).

**LiveCode's model: menus are buttons**

- A **menu button** is a button whose `style` is `menu`, with a `menuMode`: `pulldown`, `popup`, `option` (a pop-up list showing its choice), `comboBox`, `tabbed`, or `cascade`.
  Its `text` lists the items, one per line, with LiveCode's item markup: `-` alone is a separator; a leading `(` disables the item; `!c` and `!n` mark checked and unchecked; `/X` gives a keyboard shortcut; `&` before a letter marks its mnemonic; a leading tab makes the line a submenu item under the line above.
- Choosing an item sends **`menuPick pItem`** to the button (for a submenu item, `parent|child`); `the menuHistory` is the chosen line's number, and an `option` button's `label` shows the choice.
- A **menubar** is a group of menu buttons; `set the menubar of stack "x" to "groupName"` makes it the stack's menubar. On macOS it shows in the system menu bar; elsewhere at the top of the window.

**HyperCard's model, added for compatibility: menus by name**

- `create menu "Tools"`, `delete menu "Tools"`, `put "Draw,Erase" into menu "Tools"` (also `before`/`after` and `put ... into menuItem 2 of menu "Tools"`), and `put ... into menu "Tools" with menuMessages "drawIt,eraseIt"`: each item can carry its own message.
- `enable`/`disable menu "Tools"` and `menuItem "Erase" of menu "Tools"`; `the checkMark`, `markChar`, `commandChar`, and `textStyle of menuItem ...`; `the enabled of menu ...`; `the menus` (the menu names, one per line); `the number of menuItems of menu ...`.
- `doMenu "Copy"` (and `doMenu "Copy", "Edit"`) chooses an item from a script, as if the person had.
- Choosing an item sends its **menu message** if it has one; otherwise the **`doMenu itemName, menuName`** message to the current card, which handlers can intercept (`on doMenu pItem, pMenu`) and `pass` on.

**One set of menus underneath (proposed)**

- HyperCard's named menus live in the topStack's menubar group: `create menu "Tools"` makes a menu button named `Tools` there (creating the group, and setting it as the stack's menubar, when the stack has none).
  So both kinds of script see the same menus: `the menus` lists that group's buttons, and `menu "Tools"` is that button. menuMessages are kept per item alongside the button's `text`.
- **Choosing an item, in order:** if the item has a menu message, send it (HyperCard); otherwise send `menuPick` to the menu button (LiveCode); if nothing handles that, send `doMenu item, menu` to the current card (HyperCard), and if that is not handled either, the standard library's default `doMenu` handlers act on the standard items (Undo, Cut, Copy, Paste, Quit, and so on; planned).
  `doMenu` from a script starts at the same point.
- Menu shortcuts are keyboard events the backend turns into the same choice.

**Drawing menus (5.23)**

- In the browser window manager, a stack's menubar is drawn under its window's title bar by default (as on Linux and Windows); an option can draw the topStack's menubar along the top of the screen instead (as on macOS).
  Menus open on click, close on Escape or a click outside, and work with the keyboard (arrows, Enter, mnemonics, shortcuts), with ARIA `menubar`, `menu`, and `menuitem` roles.
  Pop-up and option menus open at the button.
- Native backends use the platform's menus (the macOS menu bar, Windows and GTK/Qt window menus); the items, markup, and messages stay the same.

### 5.25 Light and dark themes and color inheritance (maintainer's direction, 2026-11-29; design, not built)

**What existed before step 1 (2026-11-29):** only `graphic` had `foreColor` and `backColor` (and the HTML5 backend draws only those two).
No other kind has color properties, nothing inherits, and the page draws every card white with `color-scheme: light`, so in dark mode the window frames are dark and the cards are not.
All of this is to be replaced.

**Proposed design (names as remembered from LiveCode's documentation; check against OXT's):**

1. **Color properties on every visible part** (stack, background, card, group, button, field, scrollbar, image, graphic, the generic `part`, later player and browser): LiveCode's eight, `foreColor` (text and lines), `backColor` (fill and surface), `hiliteColor` (selection and the hilited state), `borderColor`, `topColor` and `bottomColor` (3-D edges), `shadowColor`, and `focusColor`.
   Values in every form of 5.22, stored as set.
   Empty means *inherit*.
   Patterns (`forePattern`, ...) later.
2. **Inheritance (THM-1):** an empty color comes from the owner: control, then its groups, then the card, then the background, then the stack, and finally **the theme**.
   `the effective backColor of button 1` gives the color actually used; `the backColor of button 1` gives what was set (empty if inherited).
   A stack file stores only the colors that were set, so a stack with none follows the theme everywhere it is opened.
3. **The theme (THM-2):** a set of colors by role for light and for dark: window/card surface, text, control face, control text, field surface, field text, selection, selection text, border, focus ring, disabled text, link, and accent.
   Each part kind maps its eight colors to roles (a button's `backColor` is the control face; a field's is the field surface; a card's is the window surface).
4. **Where the theme comes from (THM-3):** the host, through a new `Host::system_colors(appearance)` that returns colors by role, or nothing. macOS: the semantic system colors (`windowBackgroundColor`, `textColor`, `controlAccentColor`, and the rest, from the System color list); Windows and Linux: the platform theme; the browser: CSS system colors (`Canvas`, `CanvasText`, `ButtonFace`, `ButtonText`, `Highlight`, `AccentColor`) under the matching `color-scheme`.
   When the host gives nothing, the engine uses its **built-in generic light and dark defaults** for the current `systemAppearance`, so platforms with no window manager, no windows, or no viewport (the Wii, headless) still have a coherent theme.
   Host colors are read through the host, never by the core (no I/O in the core).
5. **Which appearance (THM-4):**
   `the systemAppearance` (LIB-4) chooses light or dark, unless the stack says otherwise: **`the stackAppearance of stack`** is `system` (the default), `light`, or `dark` (Decided, maintainer 2026-11-29), so a stack with colors chosen for one look (an old HyperCard import, say) can keep it.
   When the system appearance changes, the engine sends a message (LiveCode's name, as remembered: `systemAppearanceChanged`; check) to the open stacks, and backends redraw.
6. **Backends (THM-5):** the view (BKD-3) gives each part its **effective** colors, already resolved through inheritance and the theme, so no backend repeats the rules.
   The HTML5 backend drops its hard-coded card colors and `color-scheme: light` and draws what the view says; native controls get `color-scheme` matching the effective appearance so checkboxes and scrollbars match.
7. **Explicit colors stay explicit:** a color a script set is used in both light and dark. (Open: whether a color can be given as a light/dark pair.)

**Built (2026-11-29), step 1 (CLR-1 to CLR-5, THM-4 property):**
`color.rs` reads every form of 5.22 into ratios (`Color`, `parse`, `named`, `channel`, `to_hex`): names ignoring case and spaces (`grey` is `gray`; X11 values where X11 and CSS differ; `gray0` to `gray100`; a few CSS-only names), `#RGB`, `#RRGGBB`, `#RRGGBBAA`, whole numbers 0 to 255 with optional alpha, and ratios 0.0 to 1.0 when any part has a decimal point (CLR-1).
Out-of-range parts are an **error** (decided here; 5.22 had left error or clamp open).
Channels scale by the output range and round down with a small tolerance, so 0.5 is 127 at 8 bits and 32767 at 16, and every 8-bit value round-trips (CLR-2).
`the colorNames` lists the names (CLR-4).
Every kind except the clips has the eight colors, empty by default; a color property is checked when set, kept as written, removed when set to empty (so it inherits and is not saved), is a built-in property (no getProp, no arrays), and graphics lost their old empty `foreColor`/`backColor` defaults (CLR-5).
Stacks have `stackAppearance` (`system`, `light`, `dark`; saved with the stack).
**`the colors of <object>` (CLR-6, built 2026-12-11, as OpenXTalk's dictionary describes it):** the eight colors, one a line, in the order foreColor, backColor, hiliteColor, borderColor, topColor, bottomColor, shadowColor, focusColor (`COLOR_PROPS`); a line is empty when the object doesn't set that color.
Setting it sets each color whose line isn't empty and leaves the others; every line is checked first, so a bad color or more than eight lines is an error and changes nothing; `the effective colors` gives the eight colors used, set or inherited.
An image's colors are its picture's color table (IMG-14).
**The pixels (CLR-7, built 2026-12-18, for naming colors in the Color Swatches palette):** `foregroundPixel` (`forePixel`, `firstPixel`), `backgroundPixel` (`backPixel`, `secondPixel`), `hilitePixel` (`thirdPixel`), `borderPixel`, `topPixel`, `bottomPixel`, `shadowPixel`, `focusPixel` (`fourthPixel` to `eighthPixel`) are the eight colors as numbers, red × 65536 + green × 256 + blue, as OpenXTalk gives them on a 24-bit screen (observed in OXT-Beyond, 2026-12-17); empty when the object doesn't set the color; setting one sets the color to `r,g,b`, and empty makes it inherit.
  OXT's dictionary describes the 8-bit meaning, an index into the colorMap; no screen uses that now.
**Property synonyms (PRP-8, maintainer 2026-11-29):**
`foreColor` and `backColor` are the canonical, stored names (Decided: the shorter names are cheaper to store); `textColor` and `foregroundColor` are synonyms for `foreColor`; `backgroundColor` for `backColor`; `highlightColor` and `highliteColor` for `hiliteColor`; British `colour` for every color name and synonym (`backgroundColour`, `focusColour`); and `highlight`, `highlighted`, `hilited` for `hilite`.
`objects::canonical_prop` maps them at every place a property is read or set, so a synonym is stored, saved, and listed under the one canonical name; a custom property spelled with `colour` keeps its own name.
As remembered from LiveCode's and HyperTalk's documentation; check against OXT's.
Not yet: the X11 numbered variants (`red1` to `red4` and the like), inheritance and drawing (steps 2 to 4).

**Built (2026-11-29), step 2 (THM-1, part of THM-4):**
`the effective <color> of <object>` (any synonym) gives the color used: the object's own if set, else the nearest one set along `World::color_chain`: the object, its groups, its card, the card's background, then the stack; a part on a background goes from the background to the stack, never through a card.
When nothing sets it the answer is empty until the themes exist (step 3).
`the effective stackAppearance of <object>` gives `light` or `dark`: the object's stack's `stackAppearance`, or, for `system`, the host's `appearance` (light when the host doesn't say).
Other `effective` properties were an error until EFF-1 (2026-12-23), below.

**Built (2026-12-23), every property's effective value (EFF-1 to EFF-6), as OXT-Beyond 9.7.1 gives them (observed 2026-12-23; maintainer: "check for 'the effective' like the effective font, the effective color"):**
EFF-1: `effective` works with every property; one that doesn't inherit (ink, blendLevel, layer, lockLocation, showName, enabled, and the rest) gives its plain value.
EFF-2: `the effective textFont` and `textSize` are the object's own if set, else the nearest set along `color_chain` (groups, card, background, stack); with nothing set, the font is empty and the size 12.
EFF-3: `the effective textStyle` never inherits, as in OXT: the object's own, else `plain` (docs/oxt-quirks.md).
EFF-4: `the effective textHeight` is the one set, else the effective textSize × 4/3, rounded down (OXT: 12 for 9, 17 for 13, 24 for 18).
EFF-5: `the effective visible` is false when the object or any group it is in is hidden; its card and stack don't count (in OXT a button on a hidden stack is effectively visible); `the effective invisible` is its opposite.
EFF-6: `the effective <style> of <chunk> of <field>`: `mixed` when the chunk's runs differ, the chunk's own style when it has one, else the field's effective one; the effective textFont of a single run is the field's even where the run sets its own (OXT's quirk).
EFF-7 (maintainer, 2026-12-23: "go with your recommendations"): every kind starts with an empty textFont, textSize, textStyle, and textHeight, as in OXT-Beyond (observed 2026-12-23 for buttons, fields, scrollbars, graphics, images, players, groups, cards, and stacks), so a button or field takes its group's, card's, or stack's; the page draws with the effective textFont and textSize, which the engine puts in each part's props (`Interp::view`, as THM-5 does for colors), and a field's textHeight follows the inherited size (TBL-4).
A size or font that was set, by a script or an imported stack, is kept. OXT's effective size with nothing set is 13 and its font `(System)` on macOS; ours stay 12 and empty, the page's own.
THM-7 (maintainer, 2026-12-23): scripts read a theme color, one nobody set, as `r,g,b` (0 to 255, no alpha), as OXT-Beyond gives it (a button's hiliteColor `49,79,120`, its shadowColor `0,0,0`), in `the effective <color>`, `the effective colors`, and a run's effective color (`0,0,255` for a word set to `blue`); a color set on the object or an owner keeps the form it was set in (`red`, `#FF0000`, `10,20,30`), as in OXT (maintainer, 2026-12-23: kept, rather than reading every color as whole numbers). The theme still stores and the page still gets `#RRGGBB[AA]` (THM-2, THM-5); the alpha of a translucent theme color (our shadow and border) isn't in what scripts read.

**Built (2026-11-29), step 3 (THM-2):**
`theme.rs`.
Twelve roles: `window`, `text`, `controlFace`, `controlText`, `fieldSurface`, `fieldText`, `selection`, `border`, `bevelLight`, `bevelDark`, `shadow`, `focusRing`, each with a generic light and dark value of our own (light: white window, `#1D1D1F` text, `#F0F0F2` control face; dark: `#1E1E20` window, `#ECECF0` text, `#3A3A3E` control face; text contrasts with its surface by test).
`theme::role_for(kind, prop)` maps the eight colors: `foreColor` is control text for buttons and scrollbars, field text for fields, text otherwise; `backColor` is control face, field surface, or window; `hiliteColor` selection; `topColor`/`bottomColor` the bevels; `shadowColor`, `focusColor`, and `borderColor` their roles.
`the effective <color>` now ends there: inheritance first, then the theme color of the object's own kind, in its stack's effective appearance, stored as `#RRGGBB` (`#RRGGBBAA` for the shadow); scripts read it as `r,g,b` since THM-7 (maintainer, 2026-12-23).
Not yet: host system colors per role (step 5), drawing (step 4).

**Built (2026-11-29), step 4 (THM-5):** the view resolves colors for backends.
`view_of` gives every part, card, background, and stack its eight effective `colors` (inherited or themed, always as `#RRGGBB[AA]`, so X11 names never reach CSS) and its `appearance`; each window gets its stack's `appearance`.
`Interpreter::view_with(host)` resolves `system` with the host's appearance; `view()` treats the system as light.
The WebAssembly `xt_view` uses `view_with`.
The page (`web/backend.mjs`, `applyColors`, `cardColors`) draws cards with their surface and text colors; buttons with face, text, border, and the hilite color when pressed; fields with surface, text, border, caret, and selection (`--xt-selection`); checkboxes, radio buttons, and scrollbars with `accent-color`; tabs from the button's colors; groups see-through unless they set a backColor; a graphic's outline with its effective foreColor and its fill only from a backColor it sets itself.
Each part, card, and window frame gets `color-scheme` and an `xt-light`/`xt-dark` class from its own stack, so a dark stack is dark in a light page and the reverse.
The hard-coded white card and `color-scheme: light` are gone.
Checked by Node tests and headless Chrome screenshots (a `system` stack and a `dark` stack, with the browser light and dark).

**Built (2026-11-29), step 5 (THM-3), the host's system colors:**
`Host::system_color(role, dark)` (default `None`) gives the system's color for a theme role in light or dark, in any color form.
`theme::Look` collects, for each of the twelve roles and both appearances, the host's color where it gives a readable one and the built-in theme's otherwise, plus whether the system is dark; `view_with` and `the effective <color>` resolve through it.
The WebAssembly host answers from host info named `color.<role>.<light|dark>`.
**In the browser only the selection (`Highlight`) and the focus ring (`AccentColor`, where the browser supports it) come from the system** (maintainer's direction to inherit OS colors, applied with care): CSS's other system colors (`Canvas`, `ButtonFace`, `ButtonBorder`, ...) are the browser's defaults for plain form controls, not the operating system's theme, and looked harsh (black borders in light, white on gray in dark; checked by screenshot), so the built-in theme draws surfaces, text, and borders there.
The page measures each color under both color schemes and keeps alpha (Chrome's Highlight is translucent).
**macOS (built 2026-11-29):**
`xt` reads AppKit's named system colors once per session through `osascript -l JavaScript` (`crates/xt-cli/src/system_colors.rs`), resolving each under Aqua and DarkAqua in sRGB: window `windowBackgroundColor`, text `labelColor`, control face `controlColor`, control text `controlTextColor`, field surface `textBackgroundColor`, field text `textColor`, selection `selectedTextBackgroundColor`, border `separatorColor`, bevels `highlightColor` and `shadowColor`, focus ring `keyboardFocusIndicatorColor`; the drop shadow stays built in (AppKit's `shadowColor` is opaque).
Several are translucent (label text is black or white at about 85%), and the alpha is kept.
If `osascript` fails, the built-in theme is used.
Checked on the maintainer's Mac: dark card `#323232`, light `#ECECEC`.
Not yet: Windows and Linux system colors for `xt`, and native backends.

**Built (2026-11-29), step 6 (THM-6), the change message:**
`Interpreter::system_appearance_changed()` sends `systemAppearanceChanged` (LiveCode's name as remembered; check) to the current card, where the card, background, stack, or library may handle it; nobody has to.
The WebAssembly host sends it when host info gives an `appearance` different from the one it had (not the first report, not a repeat); `XtEngine.updateHostInfo` then runs the handlers; the page reports a change of the browser's light or dark setting through its event queue (never into a running script) and redraws.
Checked in headless Chrome by emulating the dark color scheme.
**With this and the macOS colors above, the plan of 5.25 is built; Windows and Linux system colors and native backends remain.**

**Suggested order:**
(1) the color value type and parser of 5.22, and the eight color properties on every visible kind, read and set, saved in stack files; (2) inheritance and `the effective ...`; (3) the built-in generic light and dark themes and roles, chosen by `the systemAppearance`; (4) the view's effective colors and the HTML5 backend drawing them, card surface first; (5) host system colors: the browser's CSS system colors, then macOS in `xt` (and later the native backends); (6) `the stackAppearance of stack` and the change message.

---
