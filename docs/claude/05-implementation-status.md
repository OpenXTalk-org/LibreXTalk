## 6. Implementation status (as of this file)

**Done (compiles on the maintainer's machine through the chunk and built-in steps; later steps unverified)**

- Lexer, parser, compiler, VM, REPL, `xt run`.
- Commands: `put` (`into`/`before`/`after`), `get`, `set the itemDelimiter to`, `set the <prop> of <object> to`, `add`/`subtract`/`multiply`/`divide`, `delete` (chunks and objects), `return`, `global`, `exit` (handler, `repeat`, `to top`), `next repeat`, `wait`, `try`/`catch`/`end try`, `throw`, `answer`, `ask`, the dialog forms `answer file|folder|color|effect|record` and `ask file` (5.16), `do <text> as <shell>`, `create`, `go`, `send`, `pass`, `show`, `hide`.
- Control flow: one-line and block `if`/`then`/`else`/`else if`/`end if`, including HyperTalk's one-line `if ... then ...` with `else` on the next line (an `else` statement, an `else` block closed by `end if`, or `else if`) (CTL-7); `then` on the next line, even after comment lines (CTL-13, CTL-19); HyperCard's menu forms from real stacks (`doMenu Copy Button`, `doMenu Find...`, `with menuMsg`, `there is a menu`, `there is a menuItem ... in menu ...`, `menu "x"` as a value; MNU-17 to MNU-20); `the version`, `the interpreter`, `the xionName`, `the xionVersion`, `the version of HyperCard`, all this build's own name and version (VER-1 to VER-3), which starts with the year's two digits: 26.0, then 26.0.1, with a testing build's label as 26.0-alpha.1 (maintainer, 2026-12-10); a stack's `compatibleVersion`, set when it is imported from the format's newest engine (2.4: 2.6, 2.7: 5.0, 5.5: 6.7, 7.0: 7.1, 8.0: 8.0, 8.1: 9.7.1, from OpenXTalk's "stack version" ranges and OpenXTalk Beyond's own version, observed 2026-12-10), is `the version` and `the version of HyperCard` for its scripts and its substacks' (VER-4; `the version of the interpreter` and `the xionVersion` stay this build's); after `then` or `else`, an `if` block that owns the `end if` (`if a then if b then`, CTL-20) or a `repeat` block (`else repeat ...`, CTL-21), as in HyperCard; `repeat forever | while | until | N times | with i = a to|down to b`.
- HyperCard's `the long version` (VER-5, 2026-12-24): the version in Apple's 8-digit form (`02208000` for 2.2, `26006004` for 26.0.0-beta.4), from Goodman's *Complete HyperCard 2.0 Handbook* (p. 640); a stack's `compatibleVersion` gives its own.
  `the [long] version of <stack>` (VER-6): an imported HyperCard stack keeps the four versions from its STAK block at 0x60 to 0x6C (observed in 285 stacks of HC Stuff), as a `version` property of five items, the fifth (last changed) empty. An imported OXT, LiveCode, or MetaCard stack gets only the fourth, the long form of the engine that last saved it (from its file's format, as its compatibleVersion is), as the file holds nothing else (maintainer, 2026-12-24).
  Saving fills in all five (VER-7, maintainer, 2026-12-24): the maker kept (or this version for a stack made here), this version for compacted, first changed since, and last changed, as a save rewrites the whole file (if an optimizing pass comes later, the second can mean that), and the fifth `the seconds` at the save (since 1970, as libreXTalk's seconds are; HyperCard's counted from 1904).
- **Variables (built 2026-11-28):**
  `local a, b = 5` declares handler locals that start empty (or with the value given) instead of evaluating to their own names; a second `local` of the same name in the same call keeps the value (VAR-1).
  Outside the handlers of an object's script, `local sCount = 10` declares a **script local**, shared by that script's handlers and kept between messages; first values must be a number or quoted text; setting the script resets them; they are not saved in stack files; a handler's own local of the same name hides it (VAR-2).
  `global` outside the handlers declares its names for every handler below it (VAR-4, 2026-12-03).
  Apart from `part` definitions, an object's script may hold only handlers, `local` and `global` declarations, and constants.
- **`do` and `value` (built 2026-11-28).**
  `do tScript` (no `as`) runs xTalk statements as if they were written in the current handler: they see and change its local variables and declared globals, `me`, `the target`, and its parameters (DO-1).
  `value(tExpression)` evaluates one expression the same way and gives its value (DO-2).
  Both compile the text when they run; a syntax error is a runtime error that `try` catches.
  The code runs in a frame that borrows the caller's variables and gives them back however it ends (return, error caught further out, abort), so the prompt keeps its variables.
  `return` in `do` code ends only that code and sets `the result`.
  `do` can't define handlers.
  Not yet: `value(expr, object)` and `do ... in` another object's context.
- **Messages sent later (built 2026-11-28, TMR-1 to TMR-5).**
  `send <message> to <object> in <n> [seconds|ticks|milliseconds]` (ticks by default, as for `wait`) queues the message and puts its id in `the result` (TMR-1).
  When nothing is running and a timer is due, `run` sends it; when one is waiting but not due, `run` returns the new `Status::Idle(d)`: nothing runs now, call `run` again after `d`, and events or new scripts may come first (TMR-2).
  `run_to_end` sleeps through `Idle`, so `xt run` (and a line at the prompt) ends only when no timers remain.
  The WebAssembly `run` answers `idle` with `ms`; `XtEngine.idleMs` and `tick()` let the page wake up for the next one.
  `cancel <id>` drops one; cancelling an unknown id is fine (TMR-3).
  `the pendingMessages`: one line per waiting message, `id,seconds from now,message,target`, soonest first (TMR-4).
  The message text may carry parameters after its name, separated by commas, quotes removed: `send "greet Ada, warmly" to button 1` (TMR-5; LiveCode evaluates them as expressions, Provisional).
  A timer for a deleted object is dropped.
  After `in`, an object reference takes only a real object, so `button 1 in 2 seconds` is not read as a container.
- **Names and ids (built 2026-11-29, NAM-1).**
  `the [short | long | abbreviated] name` and `the [short | long | abbreviated] id` of an object, as in LiveCode (as remembered): `the name` is now `button "OK"` (**changed**: it used to be the bare name; scripts and tests that want the bare name use `the short name`, matching LiveCode and HyperCard scripts), the long name is `button "OK" of group "G" of card "Main" of stack "Untitled"` (the stack's file name once saved), an unnamed object uses its abbreviated id (`card id 2`); `the long id` is the engine's own reference (`button id 3 of stack id 1`), so it works anywhere a reference does (LiveCode's names the card and stack file instead).
  The stored property and `set the name` are unchanged.
- **Text rules (built 2026-11-29, TXT-4).** `the caseSensitive` (comparisons, `replace`, text sorts, offsets) and `the wholeMatches` (`wordOffset`, `itemOffset`, `lineOffset` need the whole piece) are per handler like `the numberFormat`, false at the start of each, shared by `do`.
- **`beep [n]` (SND-1)** asks the host (`Host::beep`): the terminal's bell, a Web Audio tone in the page (the run answer carries `beeps`).
  **`lock screen` / `unlock screen` and `the lockScreen` (SCR-1)**: released when the script finishes; a visual effect after `unlock screen` is read and not shown yet.
  **`value(expr, object)` (DO-3)** works the expression out as if in the object's script.
- **Dates and times (built 2026-11-29, DAT-1 to DAT-6), `datetime.rs`.**
  `the [short | long | abbreviated] date`, `the [short | long | abbreviated] time`, and `the internet date` in LiveCode's English formats as remembered (`11/29/26`; `Sun, Nov 29, 2026`; `Sunday, November 29, 2026`; `3:05 PM`; `3:05:12 PM`; `Sun, 29 Nov 2026 15:05:12 -0800`); `the twelveHourTime` (default true; false gives `15:05`) (DAT-1).
  `convert <container> [from <format> [and <format>]] to <format> [and <format>]` with formats `seconds`, `dateItems`, `internet date`, and the date and time forms; it reads every format it writes plus ISO `2026-11-29`, a time alone being today's and a date alone midnight; formats are joined with spaces; text that is not a date stays as it was and `the result` is `invalid date` (DAT-2). dateItems are `year,month,day,hour,minute,second,weekday` (1 is Sunday) and roll over when out of range, for date arithmetic (DAT-3).
  Two-digit years up to 35 are 20xx (DAT-4).
  `is a date` and `sort ... datetime` use the same reading (DAT-5).
  The host gives the time and the local offset from UTC: `xt` runs `date +%z` once (macOS and Linux; Windows UTC for now), the web page sends `utcOffset` (DAT-6).
  Pure calendar arithmetic (Hinnant's day-number algorithms), no dependencies.
  `the microseconds` (also `the microsecond`, `microsec`, `microsecs`) gives whole microseconds since 1970, and `the long microseconds` adds the clock's fraction of one (DAT-8, built 2026-12-16, maintainer's request; from HyperXTalk, as OXT-Beyond 9.7.1 documents it); only after `the`, so a variable named `microseconds` still works; the browser's clock counts in milliseconds or coarser.
  DAT-9 (maintainer 2026-12-23, observed in OXT-Beyond): `english` and `system` may follow the adjective in every date and time form and in `convert` (`the long english date`, `the system time`, `convert d to long system date`); english is the plain form; system asks the host (`Host::system_date`), and with no answer, the default today, is the English form, as OXT gives on a US system.
  The page and `xt` don't answer it yet: a locale-aware system form (the browser's `Intl.DateTimeFormat`) is to do.
  DAT-10: `the [long | short | abbr] monthNames` and `weekdayNames`, one a line: the names, their first three letters, or their numbers (`short monthNames` by analogy with OXT's `short weekdayNames`, to check).
  DAT-11: `the dateFormat`, `the long dateFormat`, `the abbr dateFormat`, OXT's patterns (`%#m/%#d/%y`, `%A, %B %#d, %#Y`, `%a, %b %#d, %#Y`); `the timeFormat` is no word in OXT either.
  DAT-14 (2027-01-01): `the useSystemDate`, a handler's own setting, makes `the date` and `the time` the system's; `the english date` stays English.
  DAT-9's system forms now come from the page (`web/dates.mjs`, 2027-01-01): patterns and names told once as host info, as the engine can't ask the browser; before, no host gave them, so they were always English. `xt` still gives the English form.
- **Text commands (built 2026-11-29, TXT-1 to TXT-3).**
  `replace <old> with <new> in <container>` replaces every match, ignoring case; it is a command only when `with` follows the first expression (TXT-1).
  `sort [lines | items of] <container> [ascending | descending] [text | numeric | international | datetime] [by <key>]`: lines by default; text ignores case (`international` the same for now); numeric puts text that is not a number after the numbers in either direction; `by` works out a key per piece with the piece in the variable `each`; the sort is stable (TXT-2).
  Both compile to a `put` of the new text back into the container, as `add` does.
  `offset(find, text [, skip])`, and `wordOffset`, `itemOffset`, `lineOffset(find, text [, skip])`: the first piece that contains `find`, ignoring case, counted after the skipped ones; 0 if none (TXT-3).
  Containment and case rules are LiveCode's defaults as remembered (`wholeMatches` and `caseSensitive` false); check.
- **`switch` (built 2026-11-28, CTL-9),** as in LiveCode: `switch tValue` with `case <expr>` sections compared as `=` does (case-insensitive text, numbers by value), or a bare `switch` whose cases are conditions; statements fall through into the next case until `break`; at most one `default`, wherever it stands, taken when no case matches.
  `break` closes `try` blocks opened inside the switch; `exit repeat` and `next repeat` still reach an enclosing loop.
  `case`, `default`, and `break` are words only inside a switch.
- `repeat for each line|word|item|char x in tText` (CTL-8): the pieces are taken once when the loop starts, as for arrays; items use `the itemDelimiter`.
- Handlers: `on` (also `command`, as in LiveCode and OpenXTalk, HND-13, 2026-11-29) and `function`, parameters separated by spaces or commas or both, calls in either comma style or space style, `the result`, recursion, `global`.
- Chunk expressions (section 7).
- Built-in functions: `abs`, `round`, `trunc`, `sqrt`, `sin`, `cos`, `tan`, `atan`, `ln`, `exp`, `min`, `max`, `average` (`avg`), `annuity`, `compound`, `exp1`, `ln1` (NUM-10 to NUM-13, 2026-12-16; list functions take comma lists), `random`, `mod`, `div`, `length`, `offset`, `toUpper`, `toLower`, `numToChar`, `charToNum`, `seconds`, `ticks`, `milliseconds`, `param`, `paramCount`, `params`, plus `shell(cmd)`.
- Stack files: `save stack`, `open stack`, and the `.xtstack.html` text form (5.17).
- Substacks (SUB-1 to SUB-3, 2026-12-02): a stack can become another's substack and back; messages go on from a substack to its mainstack; a substack is saved in its mainstack's file; deleting the mainstack deletes its substacks; OXT imports keep their substacks (03-parts-and-formats.md).
- Object model, headless (section 8), including the generic `part` kind (synonyms `widget`, `control`) and the resource kinds `audioClip` and `videoClip` (5.13).
- CLI: history with arrow keys (stored in `~/.xt_history`), multi-line blocks with a `...` prompt, `:vars`, `:objects`, `:ast <line>`, `:load <file>`, `:help`, `:quit`, Ctrl-C cancels a line, Ctrl-D exits.
  `:load` reads and runs the script in the prompt's existing interpreter, so loaded handlers and state remain available; quote paths containing spaces.
  `answer` with one button just prints and continues; with several buttons Return accepts the first (default); `ask` Return accepts the default.

**Not done (do not claim these work)**

- Foreign languages other than shells and JavaScript in the page for `do ... as` (plain `do` and `value()` are done, DO-1, DO-2; JavaScript, JS-1), and `do ... as javascript in` a browser part.
- (`switch` is done, CTL-9; arrays are done, including array properties and saving them in stack files: the value type, subscripts, keys, element counts, `is an array`, `repeat for each key|element`, `delete variable`, literals, `split`/`combine`; section 7).
- The rest of the standard library layer (step 1 is built, 5.3): native module registry, protected names, `setProp` from `set the NAME`, the refactor into `librextalk-*` crates.
- `dispatch`. (Timers and arguments on `send` are done, TMR-1 to TMR-5.)
- `byte` chunks, tabular chunks. (`^`, `/* */`, and dates and times are done.)
- Toolkit trait and any GUI. Scripted `part` definitions. The binary `.xtstack` form and binary data in stack files (the text form `.xtstack.html` and substacks are done, 5.17, SUB-1 to SUB-3). Extension ABI and FFI. Packager. Legacy import beyond HyperCard 2.x cards, parts, text, scripts, and card pictures (MHC): resources, styled text.
- Strict and lenient modes (paused), reserved words, protected names and reserved errors, syntax declarations, the bytecode cache, dialect profiles, and stack file import and export.
- Color inheritance, `the effective ...`, the light and dark themes, and drawing colors other than a graphic's (5.25, steps 2 to 6; the color properties themselves are done).
- A scripted `click at` over a field sets `the clickLine` and the other click words from the engine's estimate of the layout (EVT-23, 2026-12-22): exact for monospaced text, approximate for proportional fonts, which only the page measures.
- Clip data (samples, movie bytes), which needs binary values; the containers `file` and `url`; a `no_std` core; the Wii and Wii U targets. (`the platform`, `the processor`, and `the environment` are done, 5.14.)

---

- Packages, first part (PKG-5, PKG-6, PKG-10, PKG-11, PKG-16 to PKG-19, ZIP-4 to ZIP-7, 2026-12-23, `stdlib/packages.xt`): `load extension|package from file|data ... [with resource path ...]` and `unload extension|package <id>` read script-only libraries, package folders with `package.md`, and installed OpenXTalk extension folders (`manifest.xml`, `api.lcdoc`; compiled `.lcm` never run, widgets as stand-ins or gray boxes with their properties), and the same zipped, as `.xtpkg` and `.lce`, read in memory by `xt-compress`'s zip reader; `the loadedPackages`, `the loadedExtensions` (packages too), `packageInfo(id)`, OXT's result strings; `the effective filename` (a library finds its folder). Not yet: the package folders and startup list, permissions, docs in the Dictionary page, the Package Manager palette, `xt package`.
