# Notes on the OpenXTalk dictionary

Problems found in the OpenXTalk (OXT) dictionary while checking libreXTalk against OXT's behavior: places where an entry disagrees with what OXT does, or leaves out something a script writer needs. The maintainer passes them on to the OXT project.

Each note gives:
- the entry;
- what it says, in our words (we don't copy its text);
- what OXT actually did, with the version, the date and a script to repeat it;
- a suggested fix.

The entries were read through OXT-Beyond's dictionary lookup, and the behavior was observed in OXT-Beyond 9.7.1.

## moveStopped (message)

- **Says:** it is sent when the `move` command's actions end, *or* when `stop moving` ends a movement.
- **Observed (2026-12-11):**
  - after `stop moving`, the object stays where it is and gets **no** `moveStopped`;
  - after a `move` that waits (no `without waiting`), it got **no** `moveStopped` either;
  - it came only when a `move ... without waiting` reached its end.
- **To repeat:** give a button an `on moveStopped` handler that logs its loc. Then:
  1. `move button "M" to 200,20 in 20 ticks without waiting`, then `wait 40 ticks with messages`. This logs "stopped@200,20".
  2. `move button "M" to 10,20 in 20 ticks`. Nothing is logged.
  3. `move button "M" to 300,20 in 60 ticks without waiting`, `wait 10 ticks with messages`, `stop moving button "M"`, then `wait 10 ticks with messages`. Nothing is logged.
- **Suggested fix:** "Sent when a move made `without waiting` reaches the end of its path. It isn't sent after a move that waited (the script goes on then anyway), or when `stop moving` stops the object."

## stop moving (command)

- **Says:** halts an object before its move completes. It doesn't say whether `moveStopped` follows, and the `moveStopped` entry says it does.
- **Observed (2026-12-11):** no `moveStopped` follows (see above).
- **Suggested fix:** add "The object gets no `moveStopped` message." The same goes for a move that a new `move` of the same object replaces, if confirmed.

## dispatch (command)

- **Says:** `it` is set "to indicate how the message was processed", but it never lists the values.
- **The values:** `handled`, `unhandled` and `passed`. A script needs them to use `dispatch` at all.
- **Suggested fix:** list them, as in: "`it` is `handled` if a handler took the message, `unhandled` if none did, or `passed` if every handler that took it passed it on."

## call (command)

- **Says:** a message the object's script doesn't trap goes on along the message path. It doesn't say what happens when nothing on the path handles it, what `the result` and `the target` are, or what `pass` does.
- **Observed (2026-12-11), `call "h 5" of button "B"`:**
  - inside the handler, `me` is B, but `the target` is still the caller's;
  - the handler's return value goes into `the result`;
  - a handler that passes ends quietly, with `it` and `the result` unchanged;
  - with no handler anywhere on the path, it stops with error 573, "can't find handler".
  - `call "h" in button "B"` compiles, but finds no handler. Only `of` works.
- **Suggested fix:** add these points to the description, and perhaps note that `in` isn't a form of `call`.

## wait (command)

- **Says:** the `with messages` example "DOES NOT block". That can read as though the handler goes on at once.
- **Observed:** the handler does wait the full time; only other handlers can run meanwhile. The description itself says this correctly ("the current handler is frozen").
- **Suggested fix:** make the example comment say "waits 10 milliseconds, handling other messages meanwhile".

## exists (function)

- **Says:** for a chunk of a container, `exists` always returns true.
- **Observed (2026-12-05):** `exists(line 3 of tVar)`, with `tVar` holding `x` (one line), gave **false**.
  The same run, all as the entry says: `exists(button "B")` true, `exists(button "Nope")` false, `exists(image 1)` false (no images), `exists(this card)` true, `exists(stack "NoSuchStack")` false, `exists(card 99)` false. A long id held in a variable was true, and false again once the button was deleted. Neither `exists("garbage")` nor a variable holding plain text was an error: both were false.
- **Checked again (2026-12-11):** a chunk of a variable is false even when it is there: `exists(line 1 of tVar)` with two lines in `tVar`, and `exists(word 1 of tVar)`, both gave false. A chunk of a field was **true**, even for an empty field: `exists(line 1 of field 1)`. That seems to ask whether the field exists. `there is a line 1 of tVar` gave false as well.
- **Suggested fix:** "A chunk of a variable gives false, even when the chunk is there; a chunk of a field gives whether the field exists. To check for a chunk's contents, compare it with empty."

## the "is a number" family (no entry problem, a note)

- **Observed (2026-12-11):** `"inf" is a number` is true. Nothing in the dictionary says that infinity counts, so a script that checks input with `is a number` will accept "inf". That's worth saying in the entry, or changing.
- Bare hex digits (`"3E"`) aren't a number, while `"0x3E"` and `"-0x10"` are. That's sensible, but neither entry mentions hex at all.

## paintCompression (property)

- **Says, in a cross-platform note:** on Mac OS and OS X, PICT files can be imported, and the image's paintCompression is then `pict`; such images can't be shown on Unix or Windows unless converted.
- **Likely out of date (not confirmed by a run):** the note is left over from the Revolution and early LiveCode engines. Today's 64-bit macOS engines show no sign of reading PICT. The `pict` value is still reported for a different reason: an image holding a compiled drawing.
- **Formatting:** the cross-platform note sits under "Returns: The result:", though the property sets no result. Two sentences in the description run together with no space ("development environment.The", "picture file.For images").
- **Suggested fix:**
  - drop the PICT import note, or mark it as old engines only;
  - say that `pict` now means an image holding a drawing;
  - move the note out of "Returns";
  - add the missing spaces.

## is strictly (operator)

- **Says, in an example:** `1 + 200 is strictly an integer` evaluates to true.
- **Observed (2026-12-11):** every arithmetic result is strictly a real, never an integer. `(1 + 200) is strictly an integer` is false and `(1 + 200) is strictly a real` is true. Written without parentheses, the comparison binds first, so the example doesn't read as intended either.
- **It also says** an integer is "a number with no fractional part" and a real "a number with a fractional part". In practice the kind depends on how the value was made, not on its digits: `trunc(5.5)` is a real, and `the length of "abc"` is an integer.
- **Suggested fix:**
  - use an example that really is an integer, such as `the length of "abc" is strictly an integer`;
  - say that arithmetic gives reals;
  - say that a number written in a script is a string.

## default (property) and defaultButton (property)

Observed in OXT-Beyond 9.7.1, 2026-12-11. The maintainer pressed the keys by hand in a test stack.

- **Says:** "Changing a button's default property increases its size, so it also changes its rectangle."
- **Observed:** the rect stays the same. A button at `20,20,120,44` is still at `20,20,120,44` after its default is set to true, and again after it is set back to false.
- **Says:** if more than one button's default is true, Return goes to the one "set to true most recently".
- **Observed:** it is the one whose default *changed* to true most recently. Setting a button that is already default to true again doesn't count: after A, then C, then A again, the defaultButton is still C.
- **Says:** Return or Enter sends mouseUp to the default button "when there is no active control".
- **Observed:**
  - A real Return with nothing focused sends mouseUp to the default button.
  - Return in a field types a new line there, as the note about returnInField says.
  - `send "returnKey" to this card` and `type return` don't press the default button, so the behavior belongs to the real key, not to the returnKey message. The entry doesn't say so.
  - `send "enterKey" to this card` stops with "can't find handler", while `send "returnKey"` runs.
- **Enter crashed OXT-Beyond 9.7.1 (2026-12-11, once, not repeated).** With the browse tool, a button whose default was true, and nothing focused, the maintainer pressed Enter (Fn+Return on a Mac laptop) and OXT-Beyond quit. The Claude bridge was on. So whether Enter presses the default button, as the entry says, is not known. libreXTalk treats Enter as Return. To report it, first check whether it also happens with the bridge off. Steps: a new stack; a button with `set the default of it to true`; the browse tool; click an empty spot on the card; press Enter.
- **The cross-platform note** says the default button "throbs rhythmically" on OS X. macOS stopped animating default buttons years ago (not checked on screen).
- **Suggested fix:**
  - drop the size change, or say which engines did it;
  - say "changed to true most recently";
  - say that sending returnKey doesn't press the default button;
  - update or drop the OS X note.

## borderPattern, topPattern, threeD

Observed in OXT-Beyond, 2026-12-20, with snapshots of controls whose patterns are each one color.

- **Says:** borderPattern has no effect on a field, and borderPattern and topPattern none on a graphic or an image.
- **Observed:** with showBorder true, all three draw their edges with them: the borderPattern when threeD is false, the top and bottom patterns when it is true.
- **Says** (threeD): a button sticks up, and other objects are pressed in.
- **Observed:** graphics and images stick up too; fields and groups are pressed in.
- **Suggested fix:** list fields, graphics, and images with the controls these patterns apply to.

## `unload extension` (read 2026-12-23, OXT-Beyond 9.7.1)

- **Says:** "If a module with the given identifier has already been loaded into memory, the result will be set to "module already loaded"."
- **Problem:** that describes loading, not unloading (not yet checked by running it); the `load extension` entry, where it belongs, doesn't list it. libreXTalk gives it from `load extension`.
- **Suggested fix:** move that sentence to `load extension`.
- **Also:** neither entry names `extensionInitialize` or `extensionFinalize`, which a script library's loader sends; the Dictionary has no entry for either.

## textEncode and textDecode (observed 2026-12-23, OXT-Beyond on macOS)

- **Says:** the encodings are ASCII, UTF-16, UTF-16BE, UTF-16LE, UTF-32, UTF-32BE, UTF-32LE, UTF-8, and CP1252.
- **Problem:** `"CP1252"` is an error on a Mac, and `"MacRoman"` and `"Native"`, which work, aren't listed. It also doesn't say that `ASCII` reads bytes past 127 as the native set.
- **Suggested fix:** list MacRoman and Native, say which platforms take CP1252, and describe ASCII's reading.

## uniDecode (read 2026-12-23)

- **Says:** on little-endian (Intel) machines it removes the second byte of each character; its example says `uniDecode("ABCDE")` returns `"BD"` on Intel.
- **Problem:** removing the second byte of each pair leaves `"AC"`; the example contradicts the description (not yet checked by running it). libreXTalk follows the description.
- **Suggested fix:** correct the example to `"AC"`, or the description.


## `show cards` (observed 2026-12-24, OXT-Beyond 9.7.1)

- **Says:** "The 'show number cards' form displays the number of cards, starting with the current card."
- **Problem:** OXT-Beyond 9.7.1 (2026-12-24) goes to the next card n times, so the current card is not one of the n: from card 2 of 4, `show 2 cards` shows 3 and 4. It doesn't say that each card's closeCard and openCard are sent, which they are.
- **Suggested fix:** "goes to the next card number times, sending closeCard and openCard each time".

## `listStyle` and `listIndex` (observed 2026-12-26, OXT-Beyond 9.7.1)

- **Says** (listStyle): a style is "the style of bullet to use", without naming any.
- **Observed:** disc, circle, square, decimal, lower latin, upper latin, lower roman, upper roman, and skip; anything else is an error.
- **Problem:** `the listIndex of <line>`, the number a list goes on from, works and has no entry.
- **Also:** `lower latin` numbers 26 as `az` and 52 as `bz`, not `z` and `az`.
- **Suggested fix:** list the styles, and add an entry for listIndex.

## Color names: no `lime` (observed 2026-12-26, OXT-Beyond 9.7.1)

- `lime` is an unknown color and not in `the colorNames`, though `limegreen`, `green`, `chartreuse`, and `greenyellow` are. On the web `lime` is 0,255,0, the same as OXT's `green`. libreXTalk knows it. Suggested: add it, for colors copied from web pages.

## `rtfText` leaves out settings of single lines (observed 2026-12-26, OXT-Beyond 9.7.1)

- A line's `textAlign` of justify and its `tabStops` are not in the field's rtfText, though RTF has both (`qj`, `tx`); center, right, borders, and colors are.
- A `snapshot` of a field drew a justified line of two rows like a left-aligned one. Not checked in a window.

## XML library (observed 2026-12-26, OXT-Beyond 9.7.1)

- **`revXMLDeleteAllTrees` deletes the IDE's own trees too.** All stacks and the IDE share one list of trees.
  A script run through the Claude bridge's sandbox ended with this command, and the IDE's own trees went with it: the Piano Widget's manifest had been tree 99, and `revXMLTrees()` was empty afterwards. OXT-Beyond was restarted to be safe; what else would have gone wrong wasn't tested.
  The entry suggests the command as ordinary cleaning up, and one of its examples deletes everything whenever `revXMLTrees()` isn't empty, with no warning.
  - To see it: in the Message Box, `put revXMLTrees()` lists trees no script of yours made. (Don't run `revXMLDeleteAllTrees` without being ready to restart.)
  - Suggested: say in the entry that it deletes every tree in the program, the IDE's included, and to use `revXMLDeleteTree` with your own tree's number. Better: have the IDE keep its trees where scripts can't delete them, or read them again when they are gone.
- **`revXMLAppend` adds only the first element.** The entry says that any elements in the new text become child nodes; `revXMLAppend t,"/list","<z>1</z><z>2</z>"` added only the first `z`, and the result named it, with no error.
- **`revXMLParent` of the root node** gives `/`; the entry says empty.
- **`revXMLChildContents`' depth** is described as 0 for the start node alone and 1 for its children too. The start node is never in the list: 0 gave its children, and 1 its grandchildren as well.
- **Text outside ASCII** comes back as UTF-8 bytes, not as text: `&#233;` in a node reads as two characters, `√©` on a Mac, until `textDecode(..., "UTF-8")`. The entries mention UTF-8 only for putting text in, with `uniDecode`.
- **`revXMLNumberOfChildren`' depth** is shown as optional; without it the function throws "xmlerr, invalid number of arguments".
- **`revXMLCreateTreeFromFile`'s second parameter** is described as "parse bad data"; it works as `revXMLCreateTree`'s does, the other way round: `true` refuses what isn't well-formed, and `false` tries to read it.
- **A document with a DOCTYPE before its root** gets paths that begin `/r[2]`, not `/r` (`revXMLFirstChild`, `revXMLCopyNode`, and others).
- **`copy` a control to a stack** (OXT-Beyond 9.7.1's Dictionary, 2026-12-31): the entry says "If a stack is specified, the copied object must be a card", but the maintainer's SVG Glyphs Browser copies a widget to a stack in OXT, and it goes on the card shown. libreXTalk does that (CPY-13).
- **`wideMargins`** (OXT-Beyond 9.7.1, 2027-01-01): the entry says it sets the margins to 20; `set the wideMargins of field 1 to true` makes them 14, and it reads true from a left margin of 14.
- **`metadata`** (2027-01-01): the entry doesn't say what a chunk whose characters differ gives (the first character's, not `mixed`), nor lines that differ (empty).
- **`acceleratorKey`** (2027-01-01): `Prior` and `PageDown` aren't key names, and set the key to `P`.
