# OpenXTalk quirks libreXTalk follows

Behaviors of OpenXTalk (OXT) that are surprising, but that libreXTalk copies so scripts written for OXT run unchanged (maintainer, 2026-12-11). Each one gives:
- what OXT does, with the version and date observed;
- what a cleaner rule would have been;
- where libreXTalk implements it.

Deliberate **differences** are listed at the end.

Observed in OXT-Beyond 9.7.1 unless noted. Problems in OXT's dictionary itself are in `docs/oxt-dictionary-notes.md`, and its crashes in `docs/oxt-crashes.md`.

## Kinds of values (`is strictly`, TYP-3)

Observed 2026-12-11.

- **Numbers written in a script are strings.** `5 is strictly an integer` is false, and so is `"5"`. Only a value made by arithmetic or a count has a number kind.
- **All arithmetic is real, even with whole numbers.** `2 + 3`, `6 / 2`, `7 div 2`, `7 mod 2` and `-5` are strictly reals, never integers. A cleaner rule would make whole results integers.
- **Rounding gives reals.** `trunc(5.5)`, `round(5.5)` and `random(5)` are strictly reals, though they are always whole.
- **Time is real.** `the ticks`, `the seconds` and `the milliseconds` are strictly reals.
- **Counts and positions are the only integers:** `the length`, `the number of …`, `offset`, `lineOffset`, `charToNum`, `byteToNum` and `the paramCount`.
- **`empty` is a string, not nothing.** Only a variable that was never set, or a handler that returned no value, is strictly nothing. So `put empty into x` makes `x` a string.
- **A missing array element is a string,** not nothing.
- **`-2147483647 as an integer` is a real.** `as` binds tighter than the minus sign, so this negates an integer, and negation is arithmetic.

## Conversions (`as`, TYP-4)

Observed 2026-12-11.

- **`1 + 2 as a string` converts only the 2,** so the result is still a real. That matches OXT's dictionary, but it surprises anyone reading it as `(1 + 2) as a string`.
- **`empty as a number` is 0,** while `empty as a boolean` is an error.

## Sorting (TXT-10)

Observed 2027-01-01.

- **A last return and a last comma are treated differently.** `sort lines` leaves the return after the last line at the end, while `sort items of "b,a,"` gives `,a,b`: the empty item is sorted to the front. A cleaner rule would keep both at the end.

## Existence (OBJ-45)

Observed 2026-12-11.

- **A chunk of a variable never exists.** `exists(line 1 of tVar)` is false even when the line is there, and so is `there is a line 1 of tVar`.
- **A chunk of a field stands for the field.** `exists(line 1 of field 1)` is true even for an empty field.

## Sequences and dictionaries (ARR-15, ARR-16)

Observed in OXT-Beyond 9.7.1, 2026-12-11, with arrays built element by element (its engine doesn't take `[...]` or `{...}` yet, though its dictionary documents them).

- **An array with no mark and keys 1 to N is strictly a sequence,** even though nobody made it as one.
- **`as a dictionary` keeps keys 1 to N a sequence for `is a`:** `tDict is a sequence` is true, while `tDict is strictly a sequence` is false.
- **Deleting element 1 of a sequence makes it strictly a dictionary,** but still `is a numeric sequence` (keys 2 to N have no gap).
- **An empty sequence is also a dictionary for `is a`, but not the other way round:** `empty as a sequence` passes `is a sequence`, `is a dictionary` and `is a numeric sequence`; `empty as a dictionary` passes only `is a dictionary`.

## The default button (BTN-6, BTN-8)

Observed in OXT-Beyond 9.7.1, 2026-12-11.

- **Setting a default button's `default` to true again doesn't make it the newest:** after A, then C, then A again, `the defaultButton` is C. libreXTalk does the same.
- **Setting `default` doesn't change the rect,** whatever the dictionary says. libreXTalk does the same: the ring is drawn outside the button.

## Regular expressions, rounding, and identifiers

Observed in OXT-Beyond 9.7.1, 2026-12-25.

- **`filter ... regex` ignores case, `matchText` doesn't** (REX-4): filtering follows the caseSensitive, the functions never do.
- **`replaceText` has no `\1` or `&`** (REX-3): the replacement goes in as it stands. After a match, the search sees only the text after it, so `replaceText("abab", "\bab", "-")` is `--`; and a match of nothing ends it, so `replaceText("axb", "x*", "-")` changes nothing.
- **`statRound` rounds halves in two ways** (NUM-15): to the even whole number (2.5 to 2), but away from zero at decimal places (1.25 to 1.3).
- **`codepointOffset` with a skip counts from the start of the text** (TXT-5), while `offset` and `byteOffset` count from the skipped characters on.
- **`uuid("md5", ...)` and `uuid("sha1", ...)` aren't the standard's** (RND-2): bytes 7 and 8 are swapped, so other programs make a different identifier from the same namespace and name.

## Files, filters, and the cards visited

Observed in OXT-Beyond 9.7.1, 2026-12-25.

- **`rename` writes over a file without asking** (SYS-2, on macOS): a file already at the new path is gone, and the result is empty. The word `file` or `folder` is ignored: `rename file` renames a folder too. On Windows the rename fails, as the Dictionary says.
- **`the volumes` lists macOS's hidden volumes** (SYS-6), such as `VM` and `Preboot`.
- **`filter` tests the empty piece after a delimiter at the very end** (FLT-1), though a chunk count leaves it out: `filter items of "1,2," with "*"` leaves `1,2,`.
- **The cards visited are a ring** (HIS-1, HIS-2): `go back` past the oldest goes to the newest. A card gone to after `go back` goes in just after the place, and the cards ahead stay, where a web browser would drop them.
- **`the lockMenus` starts false** (LCK-7), though the Dictionary says true.

## Forms MetaCard's IDE relies on (observed in OXT-Beyond 2026-12-17)

- **`of of` reads as one `of`** (CHK-19): `line 2 of of x` is `line 2 of x`.
- **A chunk's `of` may be left out** (CHK-20, observed 2026-12-23): `char x theBits` is `char x of theBits`, and `word 2 "a b c"` is `b`. libreXTalk allows it before a string or a plain name that is no keyword.
- **A second `else` alone on its line, in an `else` block, is skipped** (CTL-22): what follows it runs as part of the first `else` block, whatever the `if` before it decided.
- **`send` takes more parameters after commas** (HND-23): `send "go" && 1, empty, 2 to card 1` sends `go` with parameters 1, empty and 2, as if the message text were joined with commas.

## Files that can't be used (URL-10, URL-11)

Observed 2026-12-18.

- **A file that can't be read or written is no error.** `put url "file:..."` gives empty, and `the result` is "can't open file"; a script that doesn't check the result never learns of it. A cleaner rule would have been an error `try` can catch. libreXTalk keeps OXT's words in the result and also sends the host a warning that says why, in plain words ("there is no such file or folder", "permission denied"), with `the sysError` holding the system's number (`interp.rs`, `url_read`, `url_written`).

- **A folder that can't be deleted is "can't delete that file".** OXT uses the file's words for a folder too; libreXTalk does the same, since scripts may test the exact text, and the warning names the folder.
- **Every animated GIF repeats forever** until a script sets its `repeatCount` (IMG-15), even one whose file says to play once or twice. OXT-Beyond reports -1 for all three kinds (2026-12-19); libreXTalk does the same.

## Effective values (EFF-3, EFF-6, observed in OXT-Beyond 2026-12-23)

- **`the effective textStyle` never inherits** (EFF-3): a button whose group, card, and stack are bold, italic, or underlined is still `plain`, while its effective textFont and textSize do inherit. A cleaner rule would inherit all three.
- **A run's own font is passed over** (EFF-6): with word 2 of a Courier field set to Helvetica, `the effective textFont of word 2` is `Courier`, though `the textFont of word 2` is Helvetica and a range over two fonts is `mixed`. The run's own textSize, textColor, and textStyle do count. A cleaner rule would give the run's font.

## Text encodings (UNI-5, UNI-6, observed in OXT-Beyond on macOS 2026-12-23)

- **`ASCII` isn't ASCII when reading:** `textDecode` of bytes 138, 165, 201, 240 with `"ASCII"` gives ä•… and Apple's logo, the same as `"MacRoman"` and `"Native"`; writing, `textEncode("é≠€", "ASCII")` is `???`. libreXTalk reads ASCII as Native and writes `?` past 127.
- **`Native` is MacRoman on a Mac,** not ISO-8859-1; libreXTalk follows `the platform`.

## XML text as UTF-8 data (XML-6)

Observed 2026-12-26.

- **OXT:** the `revXML` functions give text outside ASCII as UTF-8 bytes: `é` reads as two characters until `textDecode(..., "UTF-8")`.
- **Cleaner:** give text.
- **Here:** the same as OXT, since scripts written for it decode the text themselves (`crates/xt-xml/src/lib.rs`, `given`).

## Differences: where libreXTalk does not follow OXT

- **HyperCard's `default` button style** is an error in OXT (`set the style of button 1 to "default"`). libreXTalk keeps it for HyperCard stacks and draws it with the default ring, but it doesn't make the button the defaultButton: only the `default` property does.
- **HCAddressing also chooses HyperCard's look for default buttons** (BTN-6): a stack with it true draws them with HyperCard's ring, elsewhere with the accent fill. In OXT it is only about addressing controls. A stack where it is true was made by or for HyperCard, so the ring fits it.
- **`send "returnKey"` presses the default button here,** because the standard library's returnKey handler does it. In OXT only a real Return key does. That lets a script or a test press it the same way a person does.

- **Keys come back in the order they were added** (ARR-14). OXT gives them in its hash table's order (`z, a, 10, 2, m` for keys added as `z, a, m, 10, 2`), which no script can depend on, so any order is compatible.

- **`"inf"` is not a number** (VAL-16). OXT counts it as one, which lets infinity into arithmetic through `is a number` checks.

- **The lasso works, as HyperCard's did** (PNT-22, PNT-28). In OXT-Beyond 9.7.1-BeyondEngine (observed 2026-12-23), `choose lasso tool` is accepted, `the tool` gives `lasso tool`, and the pointer becomes the lasso cursor, but dragging with it does nothing: after a script painted a black circle and square into an image, a lasso loop drawn by hand round the circle and then dragged chose and moved nothing, and the card was unchanged. OXT's Tools palette has no lasso icon. libreXTalk follows HyperCard instead: the loop snaps inward to the paint, Option keeps the whole loop, and the selection keeps its shape.

- **`create folder` makes the folders above it** (URL-5), like `mkdir -p`; OXT's fails when one is missing.

- **`files()` of a missing folder sets the result.** OXT leaves `the result` as it was, so a script reads an older command's result.

- **A resized image keeps its size when it is turned** (IMG-19, maintainer, 2026-12-19). In OXT-Beyond 9.7.1 `set the angle` of an image gives it its picture's own size, so one of 40 by 20 shown at 80 by 40 is 40 by 20 again at angle 0.
- **Edges of controls nobody changed (PRT-20, 2026-12-20).** OXT bevels every new field, and colored buttons, as their threeD is true. libreXTalk's keep the page's own look until their topColor, bottomColor, their patterns, or their borderWidth are set.
- **The effective text size and font with nothing set (EFF-7, 2026-12-23).** OXT-Beyond on macOS gives 13 and `(System)`; libreXTalk gives 12 and empty, the page's own. Objects start with no textSize or textFont, as in OXT, so both inherit the same way.
- **Translucent theme colors (THM-7, 2026-12-23).** Scripts read theme colors as `r,g,b`, as OXT-Beyond gives them; libreXTalk's shadow and border are translucent, and that alpha isn't in what a script reads, as OXT's effective colors are always three numbers.

- **`show <n> cards` moves n times (SHC-1, observed in OXT-Beyond 9.7.1 on 2026-12-24).** Its Dictionary says the n cards shown start with the current card, but from card 2 of 4, `show 2 cards` goes to cards 3 and 4 and ends on 4. libreXTalk does as the engine does. Each card gets its closeCard and openCard, as `go` sends them.
- **A checkbox's `hiliteBorder`** (BTN-18, 2026-12-25) is kept but draws nothing: OXT's Dictionary gives a hilited one a border around the whole button.
- **`the minimizeBox`** (WIN-49, 2026-12-26) follows the `decorations`; in OXT-Beyond it stays true after they lose `minimize`.
- **The cursors' names stand for themselves** (CST-2, 2026-12-25): `put watch` is `watch`, not OXT's 14, and `end` isn't a constant.
- **`the localNames` is in alphabetical order** (LST-2, 2026-12-25), not the order the variables were made.
- **`the commandName` in the IDE** (SYS-9, 2026-12-25): OXT gives empty; the native IDE here gives the app's command.
- **`the hostName`** (SYS-7) never uses the network; OXT's Dictionary says it looks the name up.
- **Half a character** (CHK-28, 2026-12-25): `codeunit 2` of an "a" and an emoji is U+FFFD, not half of the emoji, so joining the two halves doesn't give it back. Counts and places are OXT's.
- **`go back 2 cards`** (HIS-2) works; OXT takes only `go back 2`.
- **`the lockColormap`** can be read; in OXT reading it is an error.
- **A new scrollbar's thumb can move** (SCB-3, 2026-12-25): in OXT, setting only the `endValue` to 100 leaves a `thumbSize` of the whole range, so `set the thumbPos` to 50 gives 0. Here the thumb is held back only by a `thumbSize` a script or an imported stack set.
- **`the fontSizes` gives 0**, "any size", as OXT's Dictionary says (FNT-7); OXT-Beyond on macOS gives empty, and `fontStyles` only `plain`.
- **A line's settings** (PAR-2, PAR-3, 2026-12-25): OXT-Beyond gives a `spaceAbove` of 40000 as 4294941760; here it is an error, as a `leftIndent` that large is in both. Setting a field's text to what it already is clears every line's settings in OXT; here they stay with the lines that stay, as styles do (STY-2). Setting one on a line past the end adds the lines in OXT; here it does nothing, as styles do.
- **`revert` keeps a stack that was never saved** (RVT-1, 2026-12-25): OXT-Beyond deletes it, and `the result` is empty; here it stays, and the result says why.
- **`revXMLAppend` adds every element** of the new text (XML-7, 2026-12-26), as the Dictionary says; OXT adds only the first. A node or attribute name that XML can't have is an error; OXT takes it, and then writes a document nothing can read.
- **Paths of a document with a DOCTYPE** begin `/r` here (2026-12-26); OXT gives `/r[2]`.
- **Database text** a script didn't encode itself is stored as UTF-8 here (DB-3, 2026-12-26); OXT stores the system's own encoding (`é` as `8E` on a Mac), which other programs read wrongly.
- **`penBack`** (SYN-9, 2027-01-01): OXT takes it and keeps nothing; here it is the `borderColor`. `fillPat` of an object is OXT's `foregroundPattern`; here it is the `backgroundPattern`, which fills, as in SuperCard.
- **A condition that is neither true nor false** (TOL-13, 2027-01-02): OXT takes any text but `true` as false (`if "maybe" then`). Here only empty counts as false; other text is an error, as it is most likely a slip.
- **Moving the topmost control of a scrolled group** (SCL-8, 2027-01-02): OXT then starts the group's contents at its top again and scrolls it back to 0; here the control goes where it is put and the scroll stays.
