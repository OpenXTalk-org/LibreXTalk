## 7. The dialect as implemented (quick reference)

The full spec lives in two Claude Docs documents that the other account cannot open.
Export both to Markdown (Export menu, Markdown).
The Part Prototype Table is in the repo as `Part Prototype Table/Part Prototype Table.md`; the Dialect Spec is not exported yet (suggested: `docs/DIALECT_SPEC.md`).
They are titled **"Dialect Spec v0: Core xTalk Language"** and **"Part Prototype Table v0"**.
Rules there have IDs (`LEX-3`, `CHK-4`, `HND-12`, `OBJ-6`) and a status (Decided, Provisional, Open).
This section is the short version.

**Lexical**

- UTF-8, case-insensitive. Identifiers: letters, digits, underscore; start with a letter or underscore.
- **Currently no reserved words** (the direction has changed, see 5.8).
  A word means something only where the grammar expects it.
  The parser uses context and limited backtracking within one statement.
  Example: `word` and `line` are chunk types in `word 2 of x` and ordinary variables in `put word into line`.
- Strings are double-quoted, on one line, with no escapes. Use constants for special characters.
- Comments: `--` (the canonical form) and `#` to end of line, `//` as an equivalent of `--` (LEX-11), and `/* ... */` inside a line or across lines; an unclosed one is incomplete input (LEX-9, built 2026-11-29).
- A line ending in `\` continues, as in LiveCode and OpenXTalk, like `¬` (LEX-10, 2026-11-29).
- A **newline or a semicolon ends a statement** (outside strings and comments). `¬` at the end of a line continues it. So `repeat 3 times; put "hi"; end repeat` is valid.
- Numbers: decimal, optional fraction; no exponent notation.

**Values**

- **A value is text or an array (VAL-10, built 2026-11-28).**
  Most of the engine works on text: numbers are parsed when needed and formatted back with up to ten decimals, trailing zeros dropped; booleans are the strings `true` and `false`.
  An **array** (`value.rs`) maps text keys to values, nested freely (VAL-11).
  Keys ignore case and keep their first spelling (Provisional), and come back in the order they were added (ARR-14, 2026-12-11; was natural order); a number not written the usual way (`01`, `1.0`) is a text key.
  **An array where text is expected is empty**, as in LiveCode (VAL-12): `put tArray & "x"` shows `x`, and built-in functions see empty text.
  **An array that holds something is not empty** (VAL-19, 2026-12-19, for a maintainer's GIF script): `is`, `=`, `is not` and `<>` compare arrays by what they hold, so `tArray is empty` is true only with no elements.
  Arrays are values, not shared objects: copies are independent (VAL-13), and cheap, because the entries sit behind an `Rc` that is copied only when changed.
  A numbered list is an array with keys 1, 2, 3, ...
  (VAL-14).
  Whole values (arrays included) pass through `put ... into` a variable, `get`/`it`, globals, handler parameters, `return`, and `the result`; `put ... before/after` makes text.
  Hosts can set and read variables with `Interpreter::set_variable` and `Interpreter::variable` (VAL-15); `:vars` shows an array as "(an array of N entries)".
- **Numbers written in hex or with an exponent (VAL-16, maintainer, 2026-12-11; observed in OXT-Beyond 9.7.1 the same day):** `0x1F` and `1e3` are number literals, kept as written until used as numbers, as in OXT (`put 0x1F` shows `0x1F`; `0x1F + 0` is 31); text reads the same way (`"-0x10" + 0` is -16); bare hex digits (`"3E"`) aren't a number, and `3e` with no digits is `3` and a word.
  OXT also counts `"inf"` as a number; libreXTalk doesn't, so infinity never enters arithmetic (a known difference).
  `numToCodepoint` and `codepointToNum` are `numToChar` and `charToNum` (VAL-17); `baseConvert(n, from, to)` converts whole numbers between bases 2 to 36, with capitals (VAL-18).
- **Existence and kinds (OBJ-45, TYP-2, 2026-12-11, observed in OXT-Beyond 9.7.1):** `there is a process <name>` is whether it is among `the openProcesses`; a chunk is not an object, so `exists(line 1 of x)` and `there is a line 1 of x` are false even when the line is there, but a chunk of a field stands for the field; `is [not] an ascii string` is whether no character is above 127.
- **How a value was made: `is strictly` and `as` (TYP-3, TYP-4, TYP-5, maintainer 2026-12-11: follow OXT's quirks for compatibility and list them in `docs/oxt-quirks.md`; observed in OXT-Beyond 9.7.1 the same day, 103 cases compared):** a value can carry a kind (`Value::Typed(text, Kind)`): nothing (a variable never set, a handler returning no value), boolean (comparisons, `not`/`and`/`or`, `true`, `false`, `is a`, `there is`, `exists`, `isNumber`), integer (counts and positions: `the length`, `the number of`, the offset functions, `charToNum`, `byteToNum`, `the paramCount`), or real (every arithmetic result and math function, `random`, `the ticks`); plain text, even `5`, is a string, binary data a binary string, an array an array.
  The kind travels with the value through variables, parameters and returns, and matters only to `is [not] strictly <kind>`; equality and everything else read the text.
  `x as an integer|a number|a boolean|a string|a name|a binary string|an array` converts the value just before it, or stops with an error (an integer is whole and within 2147483647 either way; empty as a number is 0); `as` is the operator only with `a`/`an` and one of these kinds after it, and keeps an argument whole in a space-separated argument list, as `not` now does too (HND-12).
  `isNumber(x)` is `x is a number` as a function (TYP-5).
- **Sequences and dictionaries (ARR-14, ARR-15, ARR-16, maintainer 2026-12-11: "lists the way they do, and dictionaries stored as efficiently as possible for speedy element lookups"; LiveCode 11's design, documented in OXT-Beyond 0.2.8-dp.3, and observed in OXT-Beyond 9.7.1 for everything but the literals, which its installed engine doesn't take yet: 15 cases the same).**
  Keys come back in the order they were added (ARR-14; was natural order); OXT promises no order (it gave `z,a,10,2,m`).
  Storage (`value.rs`): the entries are one list in order; while the keys are exactly 1 to N, a key is found by its number with no index; the first other key builds a hash index of folded keys to positions; removing an entry keeps the order. Measured in a release build, 100,000 sets and reads of a list took 355 ms instead of 675.
  An array can carry a mark (ARR-15): `[...]` and `JSONToArray`'s lists are sequences, `{...}` and JSON objects dictionaries; `as a sequence` (keys must be 1 to N), `as a dictionary`, `as an array` (no mark) set it; changing elements keeps it; it never changes lookups or equality.
  `is strictly a sequence`: marked as one and still keyed 1 to N (or empty), or unmarked and keyed 1 to N; `is strictly a dictionary`: marked as one, or with elements and not a sequence.
  `is a sequence | dictionary | numeric sequence` (ARR-16) ask about the keys; the mark counts only for an empty array.
  JSON: a marked dictionary is an object even keyed 1 to n, a marked empty sequence is `[]`, and a list is written by number whatever order its elements were added in.
- **Elements by position, and `list` (ARR-17, maintainer 2026-12-11: "add list and element", from xTalk Builder's `element 1 of tMyList`, for the foreign function interface).**
  `element <n> of <array>`, `elements <n> to <m> of`, `the first|last|middle|any element of` (`Expr::Position`): in a list (keys 1 to N) by key number, otherwise the n-th added; negative from the end; not there is empty; a range is a marked sequence; text has no elements (empty).
  `put <v> into|before|after element <n> of <variable or element>` and `delete element <n> of ...` (`Target::Position`, ops `PutElement`, `DeleteElement`): a list is renumbered and padded with empty elements past its end (as SenseTalk pads; xTalk Builder's documentation of this wasn't readable); a variable that is empty or never set starts a list; text is an error that leaves it unchanged; an array that isn't a list can have an element replaced or deleted, not inserted; after the last element of an empty list starts it.
  A list in a variable is taken out and changed in place (`take_list`), with in-place paths for replacing, appending, and removing the last element, so 100,000 puts and reads take 348 ms, as with `tList[i]` (release build, 2026-12-11).
  **A chunk of an element as a target (ARR-18, 2026-12-24):** `put "x" into char 2 of element 3 of tList`, `before`/`after` too, and `delete word 1 of element 2 of tList`, chunks of chunks as well: the element is read into a hidden variable, its chunk changed there, and the copy put back into the element (`chunk_of_position` in `compile.rs`); other puts compile as before.
  `list` is a synonym of `sequence` in `is a`, `is strictly a`, and `as a`, as SenseTalk's `is a list` / `as a list` (Eggplant Functional 26.4 reference, read 2026-12-11) and xTalk Builder's `List` type (its Language Reference, read 2026-12-11) name one.
  **`property list` (ARR-19, 2026-12-24):** SenseTalk's `property list` and `propertyList` are synonyms of `dictionary` in `is a`, `is strictly a`, and `as a` (Eggplant Functional 26.4 reference, stk-property-lists, read 2026-12-11); only the two-word form after `is a`, `is strictly a`, or `as a` is taken, and a bare `property` is left alone, as it declares a part's property (`part ... end part`, 5.10), as in xTalk Builder (maintainer, 2026-12-24).
  Not taken: `the sequencesAsLists`, which only matters for xTalk Builder widgets (paused).
  Rule IDs are provisional; check them against the spec document.
- **Array syntax (built 2026-11-28, step 2 of 5).**
  `a["k"]`, `a["k"]["j"]`, `a[i + 1]`: each key is any expression, and its text is the key, so `a[1]` and `a["1"]` are one element (ARR-1).
  Reading a missing element, or an element of text, gives empty.
  `put v into a["k"]` stores, turning the variable and every array on the way into arrays where they are not (ARR-2); `before`/`after` join text to the element; `add`, `subtract`, `multiply`, `divide`, and chunks (`put "x" into word 2 of a["k"]`, `delete word 1 of a["k"]`) work on elements.
  `delete variable a["k"]` (or `delete a["k"]`) removes an element, nested ones too; `delete variable a` unsets the variable (ARR-3).
  `the keys of a` gives the keys one per line, in the order they were added (ARR-14); empty for text (ARR-4).
  `the number of elements in a` (or `of a`) (ARR-5).
  `x is an array`, `x is not an array`, also `is a array` (ARR-6).
  `repeat for each key k in a` and `repeat for each element e in a` walk a snapshot taken when the loop starts, so changing the array inside the loop does not change the walk; `next repeat` and `exit repeat` work; text has no elements, so the loop runs zero times (ARR-7).
  Storing into an element changes the array in place (the variable is taken out, changed, and put back, so `Rc::make_mut` finds one owner and copies nothing).
  `[` and `]` are now tokens.
  Not yet: `keys(a)` as a function.
- **Literals (built 2026-11-28, step 3 of 5), following LiveCode Script 10+.**
  `{"name": "Ada", "age": 36}` makes an array (ARR-8); `["red", "green", "blue"]` makes one with keys 1, 2, 3 (ARR-9).
  Keys and values are any expressions (`{tPrefix & "me": n * 2}`); a key's text is its key, so `{1: "a"}` gives `a[1]` and `a["1"]`; a key given twice keeps its last value; `{}` and `[]` are empty arrays; literals nest; `put` of a literal replaces the whole variable.
  A literal may span lines and end with a comma, and an unfinished one is incomplete input, so the prompt asks for more lines.
  A `{...}` literal can be a space-style argument; a `[...]` right after a word is a subscript, so pass a list literal with commas or in parentheses.
  Subscripts apply to variables only (`put f()[2]` is an error; put the result into a variable first), as in LiveCode.
  `{`, `}`, and `:` are now tokens.
  Not yet: literals in script-level constant declarations.
- **Remaining array steps:**
  (4) `split` and `combine` (**built 2026-11-28**): `split v by|using|with d` cuts text at each `d` into elements 1, 2, ...
  (a delimiter at the very end makes no empty last element; empty pieces in the middle stay); `split v by d1 and d2` cuts each piece at its first `d2` into a key and a value (a piece without one is a key with an empty value) (ARR-10); `combine` reverses both, joining in key order; a value that is not an array is left unchanged; empty delimiters are an error (ARR-11).
  They work on variables and elements, and are commands only when `by`/`using`/`with` follows the container, so handlers named `split` and `combine` still work.
  Details follow LiveCode as remembered; check against OXT's documentation.
  (5) arrays in properties and stack files (**built 2026-11-28**): a custom property can hold an array (`set the myData of button 1 to tArray`, read back whole); built-in properties (`rect`, `name`, `visible`, `label`, `script`, and the rest of a kind's prototype) stay text, and setting one to an array is an error (PRP-3); **a script is plain text only** (maintainer, 2026-11-28): setting `the script` to an array, or later to binary data, is an error, whether directly or through `set the properties of`, and the old script stays (PRP-4); `the properties of` and `set the properties of` carry array properties; `.xtstack.html` writes an array property as prettified JSON in `<xt-prop name="..." type="array">` inside the part's element, which reads back exactly (SFH-7).
  Still to do for OXT: typed values in OXT import and export and OXT typed values (codes 11 to 13 in the format PDF).
  **Literals (maintainer's notes, 2026-11-28): follow LiveCode Script (LiveCode 10+), not LCB.**
  `{"name": "Alice", "active": true}` makes an associative array; `["red", "green", "blue"]` makes a sequence, which is still an associative array, with keys 1, 2, 3; the two nest freely (`{"ports": [80, 443], "meta": {"version": 2}}`); numeric keys become text; putting a literal into a variable replaces the whole variable.
  LCB's separate List type is not adopted: one xTalk language, one kind of array.
  Pre-10 LiveCode and OpenXTalk have no literals, so a dialect profile (5.12) for them would leave them out.
  Open: whether literals may be used as script-level constants (LiveCode 10 allows it); what an array gives for comparison (`=`); OpenXTalk Beyond's own array features (ask the maintainer for its documentation).
- A variable never assigned **evaluates to its own name** (classic HyperTalk), so `put banana` shows `banana`.
  After a line of the handler that puts something into it, it is a variable: empty if that line didn't run (VAL-20, observed in OXT-Beyond 9.7.1, 2026-12-19).
  VAL-21 (2027-01-01, observed): `the convertOctals`, a handler's own setting: text of digits that starts with a zero counts in eights in arithmetic, comparisons, and functions of numbers; a 9 counts 9. OXT leaves numbers written in the script alone, and converts chunk numbers; here it is the other way round.
- Constants (case-insensitive, **cannot be assigned**, take precedence over variables): `empty`, `true`, `false`, `pi`, `space`, `tab`, `comma`, `colon`, `slash`, `backslash`, `quote`, `return`, `cr`, `linefeed`, `lf` (all one newline, a line feed, not a carriage return, to match OpenXTalk and xBuilder), `crlf`, `formfeed` (12), `eof` (4), `null` (0).
  Planned: `up`, `down`, `zero` to `ten`.

**Operators (loosest to tightest)**: `or`; `and`; `=`, `<>`, `is`, `is not`, `is [not] among the items|words|lines|chars of` (OPR-3), and the checks `is [not] a number | integer | point | rect | boolean | color` and `is [not] an array` (TYP-1); `<`, `>`, `<=`, `>=`, `contains`, `begins with`, `ends with` (OPR-2), `is in`, `is not in`; `&`, `&&` (adds a space); `+`, `-`; `*`, `/`, `div`, `mod`; `^` (OPR-1); unary `-` and `not`.
`and` and `or` stop at the left side when it decides: `false and x` and `true or x` never evaluate x (EXP-13, 2026-12-22, from OXT-Beyond's Dictionary entry for `and`, read that day).
`value of x` and `the value of x` are `value(x)`, and `version` may go without `the` before `of` (`version of HyperCard ≥ 2.1`), as HyperCard 2 stacks write them (EXP-14, 2026-12-24, real stacks, MHC-27).
Parentheses close off an object's selector: in `go cd (selectedText of me)`, `of me` belongs to the expression inside (EXP-15, 2026-12-24).
`send <message>` without `to` sends it to the object whose handler sends it, as OXT-Beyond's Dictionary entry for `send` says (HND-31, 2026-12-24, read that day).
HND-32 (2026-12-25, found in the maintainer's Piano Widget demo, made in OpenXTalk): a message sent with `send`, now or later, that nothing on the path handles but that is a statement (`send "get doNoteOn(5)" to widget "Piano" in 160 milliseconds`) runs as one, with the target as `me`; a handler of that name comes first, and a system message nobody handles is still ignored.
  HND-33 (2027-01-01): `the recursionLimit`, 400 bytes a handler, so 1,000 at first, from 50 to 10,000.
Comparison is numeric when both sides are numbers, otherwise case-insensitive text.
Empty counts as 0 in arithmetic, `+ - * / div mod ^`, unary minus, and so in `add`, `subtract`, `multiply` and `divide`, as in OpenXTalk; the host gets a warning; comparisons are unchanged, so `0 is empty` is false and `5 > empty` compares text (OPR-7, maintainer, 2026-12-09).
OPR-7 (2026-12-31, from OpenXION's dictionary): comparisons in words are the signs' synonyms, and bind as they do: `is greater|more|bigger than`, `is|comes after` (`>`); `is less|fewer|smaller than`, `is|comes before` (`<`); `is equal to`; `does not equal`; and the `is not` forms. `is before` is one only with a value after it, so `if x is before then` compares with the word.
A variable never set is empty, not its own name, to `add`, `subtract`, `multiply` and `divide` (2026-12-19), so `add 6 to tRead` starts from 0.
Word operators are recognized only in operator position.

**Chunk expressions**

- Types: `char`/`character`, `word`, `item`, `line`, plural forms accepted.
  Also `token` (CHK-17), `trueWord`, `segment`, `sentence`, and `paragraph` (CHK-22 to CHK-25), each with the plural, every ordinal and range, `the number of`, `put into|before|after`, and `delete`, in variables and fields.
  **CHK-21 (maintainer, 2026-12-23: match OXT; observed in OXT-Beyond the same day):** a word that starts with a quotation mark runs to the next one, spaces and returns included, and keeps its quotes; the closing quote ends the word even when letters follow (`"a b"c` is two words); with no closing quote the word runs to the end of the text; a quote inside a word is an ordinary character.
  HyperCard 1.0's words are split by spaces only (1987 User's Guide), so there a quoted phrase is several words; libreXTalk follows OXT.
  Not checked in OXT yet: a quoted word with a return inside it (here it runs across the return), and words split by a no-break space (here any Unicode white space splits words).
  **CHK-22 (2026-12-23, observed in OXT-Beyond):** `trueWord` follows the word boundaries of Unicode Standard Annex #29 (`segment.rs`), and only pieces holding a letter, a digit, or an ideograph are trueWords: `it's a dog-eat-dog world, ok?` has 7 (it's, a, dog, eat, dog, world, ok), `U.S.A.` is `U.S.A`, `3.14` and `1,000` are one each, `'quoted'` is `quoted`; deleting a trueWord removes it alone, so `delete trueWord 3` of that text gives `it's a -eat-dog world, ok?`.
  Without Unicode tables in xt-core, classes come from Rust's `char` methods and short lists; ideographs and hiragana are one a word (ICU joins them by a dictionary), and the Hebrew rules WB7a to WB7c are left out.
  **CHK-23 (2026-12-23, observed):** `segment` is split as `word` is, quoted strings included; no case where they differ was found.
  **CHK-24 (2026-12-23, observed):** `sentence` follows the sentence rules of the same annex: a sentence ends after `.`, `?`, `!` and any closing quotes or brackets when spaces follow, and at each return, and keeps those spaces and the return, so the sentences together are the whole text (`sentence 2 of "Hello there. How are you? Fine!"` is `How are you? `); a period doesn't end one before a digit, inside an initial, or before a lowercase word; `Mr.` does end one; an empty line is a sentence of its own.
  **CHK-25 (2026-12-23, observed):** `paragraph` is the text between returns whatever the lineDelimiter is; empty paragraphs count; a return at the very end ends the last (CHK-18); U+2028 and U+2029 don't split paragraphs; past the end, `put` adds the text at the end with no returns, as for words (`put "X" into paragraph 4 of "aa" & return & "bb"` gives `aa`, `bbX`).
  Past the end, `trueWord`, `segment`, and `sentence` also add the text at the very end.
  **CHK-26 (2026-12-23, observed):** `trueWordOffset`, `segmentOffset`, `sentenceOffset`, `paragraphOffset`, and `tokenOffset` count as `wordOffset` does (TXT-3), with the number of chunks to skip, the wholeMatches (TXT-4), and the caseSensitive; OXT has no `charOffset` and no `wholeWordMatches`.
  `delete token` removes the token alone and keeps the spaces around it (CHK-17, observed the same day).
  Ordinals: `first` to `tenth`, `last`, `mid`/`middle` (piece n/2 + 1), `any`.
  Numbered, expression-indexed (`word i + 1 of x`), ranges (`word 2 to 4 of x`), nested (`word 3 of line 2 of x`).
  `of`, `in`, `from` are interchangeable.
  A chunk binds to the nearest operand: `first word of "a b" & "!"` is `(first word of "a b") & "!"`.
- Counts: `the number of words in x` (the `the` is optional).
- Write with `put ... into|before|after <chunk> of <variable or field>`.
  Beyond the end, items and lines pad with delimiters so the text becomes the piece named; words and characters have no empty pieces to add, so the text goes at the end (`put "!" into word 5 of "a b"` gives `a b!`); a range running past the end replaces what is there; before the start, or a range that ends before it starts (`char 3 to 2`), inserts at that spot; never an error (CHK-16, as remembered from HyperCard and LiveCode, Provisional: check against OXT).
  **CHK-18 (maintainer, 2026-12-10: match HyperCard and OXT; observed in OXT-Beyond 9.7.1-BeyondEngine the same day):** one delimiter at the very end of the text (a return, the itemDelimiter, a tab for cells) ends the last piece rather than starting an empty one: `"a,b,"` has two items, `"a" & return` one line, `","` one empty item, `"a,b,,"` three; `line -1`, `the last line`, `repeat for each`, and `split` agree; putting into the next piece uses that delimiter (`put "c" into line 3 of ("a" & return & "b" & return)` gives three lines, no empty one); deleting the last line leaves its delimiter before it. Before, the trailing delimiter started an empty last piece. Words, characters, and bytes are unchanged.
  `delete <chunk> of ...` removes the chunk plus one delimiter (the following one, or the preceding one for the last chunk); deleting a chunk that doesn't exist does nothing.
  **CHK-27 (2026-12-23, as LiveCode does, reported by the packages work; not yet observed in OXT-Beyond):** when the last piece has a delimiter at the very end after it, the one that ends it (CHK-18), deleting it takes that delimiter instead of the one before: deleting line 1 of `return` or of `"a" & return` leaves empty, item 1 of `"a,"` leaves empty, and line 2 of `"a" & return & "b" & return` leaves `"a" & return`.
  **CHK-28 (2026-12-25, numbers observed in OXT-Beyond):** `codeunit` counts in UTF-16 units; text here is UTF-8 and can't hold half a surrogate pair, so a half read alone, or left behind by a change, is U+FFFD (OXT keeps the half); that is one unit too, so counts and places stay right.
  **Reading a chunk that doesn't exist gives empty**, as in HyperCard, LiveCode, and OpenXTalk, and a range partly past the end reads what is there (CHK-15, 2026-12-02, reversing commit `4835f21`); `the result` is not changed, and the host gets a warning (`Host::warn`, WRN-1, 5.6).
  Empty text has no chunks.
  Characters are Unicode code points.
- `the itemDelimiter` is settable, may be several characters, must not be empty; since DLM-3 it belongs to the handler that sets it.
- **The table delimiters (DLM-1, maintainer, 2026-12-10; from OXT-Beyond's dictionary and observed there the same day):** `the lineDelimiter` (`lineDel`, a return) splits lines; `the columnDelimiter` (`columnDel`, a tab) and `the rowDelimiter` (`rowDel`, a return) split a table's cells and rows: the `cell`, `column`, and `row` chunks follow them (`row` is its own chunk kind, the same as `line` until the two are set apart), as OpenXION's row and column chunks follow its delimiters (whose defaults, U+FFF1 and U+FFF0, aren't taken: OpenXTalk's come first).
  Each is settable, any text but empty, as the itemDelimiter is.
- **The delimiters belong to the handler (DLM-3, maintainer, 2026-12-10: like OXT; observed in OXT-Beyond 9.7.1-BeyondEngine the same day):** the itemDelimiter, lineDelimiter, columnDelimiter and rowDelimiter are kept on each handler's frame, as the numberFormat and the caseSensitive are: every handler starts with the defaults (a handler a script calls too), and its settings end with it; code run by `do` or `value` shares its caller's and gives them back. Before, they were global and stayed set.
  `columnDel` and `rowDel` work in OXT-Beyond though its dictionary doesn't list them; no new short forms were made (maintainer: use the names other xTalks have), so there is no `colDel`; MediaTalk's `colDelim` and `rowDelim` are a dataSheet's properties for importing data, which libreXTalk doesn't have, so they aren't mapped.
  A field's own lines and cells (the page's table fields, cell editing, `the clickLine`) stay returns and tabs.
- **split and combine by row and by column (DLM-2, 2026-12-10, as OXT-Beyond does, observed with the test's script):** `split x by|using|with row` makes an array of the rows; `by column`, element k is cell k of every row joined by the rowDelimiter; `combine` reverses them, taking numbered keys in number order (any other key is an error, as OpenXTalk allows only numbered keys there).

**Handlers and calls**
- `return x for error` and `return x for value` (HND-18, 2026-12-18, as OpenXTalk's dictionary has it): for error, `the result` is x and a function gives empty (a command empties the caller's `it`); for value, `the result` is empty and a function gives x (a command puts x into the caller's `it`).

- `on name params ... end name` (commands) and `function name params ... end name` (values). Parameters may be separated by spaces, commas, or both.
- Two call styles, a call may not mix them: **comma style** (`setup x + 1, "go"`, each argument a full expression) and **space style** (`setup x "go" (y + 1)`, each argument one token or a parenthesized expression). Function calls need no space before the parenthesis (`double(21)`).
- Missing arguments are empty, extra ones are ignored. `return` in a command handler sets `the result`.
- Nesting limit 1000. Handler names may be any word.
- `exit to top` stops everything (`exit to HyperCard` is accepted as an alias).
- **`quit [exitCode]` (QIT-1, 2026-12-10, from HyperCard, MetaCard, and LiveCode; needed by MetaCard's IDE):** stops every script, as `exit to top` does, then asks the host to end the program (`Host::quit`): `xt run` exits with the code (0 by default); the page can't close itself, so it says so in the Console and stays open. A code that isn't a whole number is an error. `shutdownRequest` and `shutdown` aren't sent yet.
- **`quit` in a native app (QIT-2, 2026-12-26):** the app ends as by its own Quit: a standalone at once, the IDE after asking about unsaved stacks. The exit code isn't passed on.
- **`quit` in a web page (QIT-3, maintainer, 2026-12-26):** the page asks whether to reload, which starts the stack or the IDE again; Not Now, or Escape, leaves the stacks open, and they still work. The browser itself asks first if stacks have unsaved changes.
- **What the engine knows and holds (LST-1, 2026-12-10, from MetaCard, which its IDE reads at startup):** `the commandNames`, `the functionNames`, `the propertyNames` (built-in words only, sorted, one per line; the commands are `COMMAND_NAMES` in `parser.rs`, each with a dictionary entry, lowercase and with the control words, declarations and `print`, as OXT-Beyond lists them, observed 2026-12-10), `the globals` (by commas, as first declared), `the mainStacks` (main stacks in memory, substacks left out), `the windows` (open stacks, front to back), and `the menubar` with no `of` (the long name of the group in use: the top stack's own, else the defaultMenubar; empty when none). Each but the menubar also has a call form.
  Since 2026-12-25 they also have every command, function, and property the dictionary says works, from `src/known-words.txt`, which a test keeps in step (DIC-6), and there is `the constantNames`.
  Against OXT-Beyond 9.7.1's own lists that day: commands 122 of 143, functions 269 of 324, properties 434 of 763, constants 48 of 49.
  `the stacks` (LST-3), `the directories` (FLD-5), the `event...Key` functions (KEY-13), and `fontSizes` and `fontStyles` (FNT-7), 2026-12-25; their answers and differences are in the dictionary.
  FNT-8 (2027-01-01, `interp/fonts.rs`, `font_file.rs`): `start using font file <path> [globally]`, `stop using font file`, and `the fontFilesInUse`, as OXT's dictionary describes them; the engine keeps the file and reads only its names and styles, and the result is "can't load font file" when it can't; `globally` warns, as no host can do it.
  FNT-9 (2027-01-01, `web/loaded-fonts.mjs`): the view's `fonts` lists the loaded fonts by address, and the page asks for each one's bytes once and gives it to every document it draws in; measuring loads them first, and snapshots and PDFs carry those they use.
  FNT-10 (maintainer, 2027-01-01: the wording): `embed font file <path> [in <stack>]` keeps a font in the stack's custom property set `xtFonts`, by file name, and it is in use while the stack is open; `remove font file` takes it out; the result says when the font is marked as not to be embedded.
  Commands, 2026-12-25: `seek` (STR-9), `clear` (SEL-20), `log` and `the logMessage` (LOG-1), `revert` (RVT-1), `compact` (CMP-2, nothing to do here), `breakpoint` (DBG-1, nothing until there is a debugger), `sheet` and `drawer` (WIN-48: a modal dialog and a palette, as OXT's dictionary has them where a system has neither).
  `revert` reads the file before it touches the stack, and refuses a stack never saved, which OXT-Beyond deletes (`docs/oxt-quirks.md`).
- **A handler's variables by name (LST-2, 2026-12-25):** `the localNames` (parameters, variables, script locals, a line each) and `the variableNames` (a fourth line for its globals), as OXT-Beyond gives them, but in alphabetical order; `the globalNames` is `the globals`.
- **Regular expressions (REX-1 to REX-4, 2026-12-25):** REX-1: `regex.rs`, our own matcher with no dependency, in Perl's notation: sets, groups, named groups, back references, lookahead, lookbehind, lazy and possessive repeats, flags.
  It keeps its own list of ways to try, not the call stack, and stops with an error after 20 million steps instead of hanging.
  REX-2: `matchText` and `matchChunk` put their groups in variables, compiled as `Op::Match` when all the arguments after the pattern are plain variables.
  REX-3: `replaceText` puts the replacement in as it stands, and stops at a match of nothing.
  REX-4: `filter ... regex` follows the caseSensitive, though the functions don't.
- **`merge` (MRG-1, 2026-12-25):** each `[[...]]` and `<?...?>` is a call of its own in the caller's variables, inside a `try`, so one that fails is left as written.
- **Digests, random bytes, identifiers (DIG-1, RND-1, RND-2, 2026-12-25):** DIG-1: MD5, SHA-1, SHA-2, and SHA-3 in `digest.rs`, checked against the published examples.
  RND-1: the host gives a secret start once (host info `randomSeed`), and SHA-512 makes the bytes from it; a host without one gets a warning.
  RND-2: `uuid`; those made from a name have OXT's byte order, not the standard's (`docs/oxt-quirks.md`).
- **Matrices and sets of keys (ARR-20, ARR-21, 2026-12-25):** ARR-20: `matrixMultiply`, `transpose`, `extents`, `vectorDotProduct`.
  ARR-21: the commands `union`, `intersect`, `difference`, and `symmetric difference`, with `recursively` for the first two and `into`.
- **More of `filter` (FLT-2 to FLT-4, 2026-12-25, observed in OXT-Beyond 9.7.1):** FLT-2: `keys of` and `elements of` an array, with wildcards or `regex`; text has no keys, so its result is empty.
  FLT-3: `where <test>` works the test out for each piece in `each`, as code of the same handler (`for_each_piece` in `compile.rs`, shared with `sort ... by`), so it can call handlers and wait.
  FLT-4: a source that isn't a container (a property, a literal, anything in parentheses) puts its result into `it`.
  FLT-1 changed: a delimiter at the very end has an empty piece after it, tested like the others, so `filter items of "1,2," with "*"` keeps it; before, it was always dropped.
- **Arrays as bytes (ARR-22, ARR-23, 2026-12-25):** `arrayEncode` and `arrayDecode` in `array_code.rs`: a 6, then one typed value as custom properties have in stack files of format 7000 (OXT-3), checked against the bytes OXT-Beyond gives for small arrays.
  Decoding makes nothing ready for a count the data claims, stops at 100 levels, and gives an error for damaged data.
- **Properties for older scripts, and settings (2026-12-26, values observed in OXT-Beyond 9.7.1 on 2026-12-25):** TXT-6: `unicodeText`, `unicodePlainText` (read-only), `unicodeLabel`, `unicodeTitle`, and `unicodeToolTip` give and take the plain property's text as UTF-16, low byte first, for the kinds that have them in OXT; not yet for a chunk of a field.
  RND-3: `the randomSeed`: the same seed gives the same random numbers, though not OXT's own; it doesn't touch `randomBytes`.
  DAT-12: `the centuryCutoff` (35), for `convert` and `sort ... dateTime`; `is a date` doesn't need it.
  LST-4: `the propertyNames` has a player's properties and `tool`, `stacksInUse`, `systemAppearance`, `screenMouseLoc`, `loadedExtensions`, and `logMessage` too, which were built but not listed.
- **NUM-16 (2027-01-02):** `round(number, places)`, as in LiveCode; places below 0 round to tens, hundreds, and so on; a half rounds away from 0.
- **More functions as OXT-Beyond has them (2026-12-25):** NUM-15: `asin`, `acos`, `atan2`, `statRound`. TXT-5: `byteOffset`, `codepointOffset`, `codeunitOffset`. GEO-7: `within` and `intersect`, by the objects' rects only. BTN-17: `hilite` and `unhilite` a button.
- **More constants (CST-2, 2026-12-25):** `zero` to `ten`, `infinity`, `scrollbarFactor`, `endOfFile`; all give way to a variable of that name, as in MHC-25.
- **`choose (<expression>) tool` (TL-2, 2026-12-10, from MetaCard's tools palette):** the tool's name worked out, with or without ` tool`.
- **The object tools draw new controls (TL-3, maintainer, 2026-12-11: the classic MetaCard way; observed in OXT-Beyond 9.7.1 the same day with its `drag` and `click at`):** with the button, field, scrollbar, graphic, image, or player tool, a press and release on a card's window (not a palette's) make that control: a drag from its press to a pixel past its release (corners on the grid, whichever way it goes), a line graphic from the press to the release, a click one of the kind's size around it (button 102 by 22, field 250 by 56, player 155 by 118) or 1 by 1 at it; template first, then `new<Kind>` to it, and it is selected; the tool stays; `undo` and `redo` take it back and make it again (`EditEvent::Create`, `Step::Created`). OXT-Beyond's `drag` up and to the left made a default-size button at the start, maybe only its `drag`'s doing; here it gives the rect the drag covered. A press that starts on a control selects it and makes none (OXT-Beyond's second click on a new button made no other). Not yet: polygons point by point, freehand curves, and the paint tools.
  TL-8 (maintainer, 2026-12-19: shapes drawn live, without flicker): while the mouse is down the page shows the control as it would be made; the engine makes it and takes it back (`create_preview`), once a display frame, and it stays until the kept one is drawn. A player and other kinds made of parts still show a box.
  TL-9 (maintainer, 2026-12-19): the control just drawn is selected until something else is, so while an object tool is chosen Delete, Backspace, the arrow keys, and undo act as with the pointer tool; with nothing selected Delete and the arrows are the card's.
  TL-10 (maintainer, 2026-12-19: "fill in any gaps there may be for dealing with Graphic Objects"): with the polygon style the graphic tool draws from click to click, as the polygon paint tool does (PNT-20; `cornerByCorner` in `backend.mjs` serves both): a double click or Return ends it, the first corner closes it, Escape drops it.
  With the curve style it follows the mouse, and keeps only the points that show the line within a pixel (`path::thinned`), so its handles can be used. Polygon corners keep to the grid, curves don't. `drag` in a script still makes one line, as in OXT.
  TL-11 (maintainer, 2026-12-20): choosing any other tool ends a polygon still open, painted ones too, and keeps it as far as it got; the page sees it by the card being drawn anew, so it works from a palette in its own system window.
  Command-click (Control elsewhere) or Option-click on the card, with the polygon or curve style, ends the shape and goes back to the Edit (pointer) tool with the shape selected.
  TL-28 (maintainer, 2026-12-26): while an object tool draws controls, Command, Control, or Option (Alt) pressed and let go alone chooses the pointer tool; the arrow cursor shows while it is down; with another key (a shortcut such as Command-Z) or the mouse button down the tool stays, and the paint tools keep these keys.
  TL-29 (maintainer, 2027-01-01): the tool under the mouse in the Tools palette gets a light highlight in a light window and a dark one in a dark window, so its label and icon can be read.
- **A double-click on an object tool in the Tools palette places one (TL-4, maintainer, 2026-12-11):** a click chooses the tool to draw with; a double-click (EVT-9) also makes one in the middle of the card in front, from the template the click set, at the size a click with the tool makes (a scrollbar 128 by 20, a graphic or image 100 by 100, so it can be seen), and selects it (the palette's `toolsPlace`).
  The palette tells a double-click by the tool pressed twice within half a second, not by the object, since the mouse may move from the icon to the label (2026-12-19); Browser and SVG Icon make only one.
- **The Tools palette's Browser, Table Field, and Data Sheet (TL-5, maintainer, 2026-12-11: the browser is one of libreXTalk's standard parts):** the Controls section has a Browser, which makes a browser part, 320 by 240, in the middle of the card in front; the browser part answers to OpenXTalk's widget kind `com.livecode.widget.browser`, so `create widget as "com.livecode.widget.browser"` makes one too (OXT-Beyond 9.7.1 makes a widget 128 by 32, observed 2026-12-11).
  Table Field makes a field with the table style; Data Sheet one set up as `create dataSheet` makes it (the table style, mediaTalkAddressing, colWidth 100, rowHeight 17); both are placed 300 by 136 by a double-click.
  `table field` and `datagrid` aren't tool names in OpenXTalk, so both use the field tool with a template.
- **The press picks a tool, and Edit lights with it (TL-7, maintainer, 2026-12-19: "single click to select"; "parts and paints tools should automatically put the Engine into edit mode and hilight the edit tool icon"):** the Tools palette chooses on `mouseDown`, since each icon is an object over its button and a click that slid from one to the other chose nothing (20 of 21 tools, measured); with any tool but browse the Pointer (edit) tool is lit beside the one in use.
  The engine sends `xtToolChanged` when the tool changes, from a script too, and the library tells the palette, which no longer polls.
  The Controls section has an SVG Icon, which makes an svgIcon part 48 by 48 in the middle of the card in front, as the Browser does.
- `wait n [ticks|seconds]` (ticks by default; `tick`, `second`, `secs`, `sec` accepted), `wait until cond`, `wait while cond`, each optionally followed by LiveCode's `with messages` (CTL-10). The handler pauses, the host keeps running.
- **`wait ... with messages` (CTL-14, maintainer, 2026-12-11: non-blocking forms wherever they make sense):** events run their handlers on top of the waiting one, and it goes on when they are done: `wait n with messages` keeps a deadline and checks it each time it comes back, and `wait until` and `wait while` check their condition again; a plain `wait` holds events back until the script ends, as in LiveCode.
  The engine takes events while the running handler is marked as waiting with messages (`Interpreter::is_waiting_with_messages`); the web engine answers `idle` for such a sleep, so the page's job ends and its timer carries the script on.

**Other rules worth knowing**

- `the NAME of X` resolves to a built-in function if one exists (`the length of x`), otherwise an object property. Parenthesized `name(args)` always calls.
- User handlers override built-in functions of the same name.
- `answer`/`ask` are host calls; the default host picks the first button and the default text. The dialog forms (`answer file`, `ask file`, `answer folder`, `answer color`, `answer effect`, `answer record`) go through `Host::choose` (5.16).
- `try ... catch e ... end try` catches runtime errors (not syntax errors). `throw "message"` raises one.
- `shell(cmd)` blocks the host and returns standard output (CRLF changed to LF, trailing newlines kept), setting `the result` to the exit status.
  Standard error is discarded; add `2>&1` to see it.
  Commands get no standard input.
  `do <cmd> as <shell>` with `shell`, `sh`, `bash`, `zsh`, `dash`, `ksh`, `fish`, `csh`, `tcsh`, `powershell`, `pwsh`, `cmd`, or `applescript` (through `osascript`, macOS only, 2026-11-29) pauses only the script, puts output in `it` and the exit status in `the result`.
  **Shell access is denied unless the host allows it.**
  The prompt allows it; `xt run file.xt` needs `--allow-shell`.

**Synonyms** are data tables mapping aliases to canonical terms (`bkgnd`/`bg` to `background`, `cd`, `btn`, `fld`, `msg`, `prev`, `hilite`, `colors`/`colours`, `secs`, and so on).
Built for properties (PRP-8): the color synonyms (`textColor`, `foregroundColor`, `backgroundColor`, `highlightColor`, `colour` spellings) and `highlight` for `hilite`.
Planned: a load-time check that aliases never collide.

**Short forms (SYN, maintainer 2026-12-23: "check that all the abbrv. forms of keywords like selObj or itemDel are supported"):** checked against OXT-Beyond's own `the propertyNames`, `the functionNames`, and `the commandNames` (2026-12-23).
SYN-1: built-in functions have OpenXTalk's other names, kept in one table in `builtins.rs` and listed in `the functionNames`: `secs` and `sec` for `seconds`, `millisecs`, `millisec`, and `millisecond` for `milliseconds`, `tick` for `ticks`; `second` stays an ordinal; a variable named `sec` stays a variable in `char sec of x`.
SYN-2: after `wait` and `send ... in`, every unit has its short and singular forms (`sec`, `secs`, `second`, `millisec`, `millisecs`, `millisecond`, `ms`, `tick`); `microseconds` (`microsecond`, `microsecs`, `microsec`) is libreXTalk's own unit, to match `the microseconds`.
SYN-3: `the long seconds`, `the long ticks`, and `the long milliseconds`, in each spelling, give the time with its fraction, six decimal places at most with trailing zeros left off, as OXT-Beyond writes them (observed 2026-12-23).
SYN-4: object properties have OpenXTalk's short forms, in `canonical_prop`'s table: `vis`, `inv`, every spelling of `hilite` (`highlite`, `hilight`, `hilighted`, `highlited`), `botLeft`, `botRight`, `rectangle` for `rect`, `num` for `number`, `thumbPos`, `lineInc`, `pageInc`, `wmPlace`, `bgBehavior`, and the long `acceleratorKey`, `acceleratorText`, `acceleratorModifiers` for `accelKey`, `accelText`, `accelMods`.
SYN-9 (maintainer, 2027-01-01: real synonyms, not stubs): SuperTalk's pen and fill names: `penWidth` and `penHeight` are the `lineSize`, `penFore` the `foreColor`, `fillFore` the `backColor` (as OXT maps them), and `penBack` the `borderColor` (OXT's does nothing; its Dictionary explains it so).
  In SuperTalk the two colors of each replace the black and the white of its pattern (Michel, *SuperCard Handbook*, 1989); `fillBack`, the white of a fill's, has no counterpart here and isn't one of them.
  `markerColor` and `markerFillColor` are the `hiliteColor` and `borderColor`, which draw a graphic's markers. Global `penFore`, `fillFore`, `fillPat` are the paint tools' `penColor`, `brushColor`, `brushPattern`.
`invisible` (`inv`) is the opposite of `visible`, kept as `visible` only, as PRT-17 keeps `enabled`.
SYN-5: global words have them in the parser's table (PRP-9): `penPat`, `explicitVars`, `preserveVars`, `editBg` and `editBkgnd`, `vcPlayer`, `cmdKey`, `ctrlKey`; where the long form isn't built (`editBackground`, `videoClipPlayer`), both stay unbuilt together.
SYN-6: the statistics functions' other names (`ceil`, `stdDev`, `sampStdDev`, `sampleStandardDeviation`, `popStdDev`, `sampVariance`, `sampleVariance`, `popVariance`, `avgDev`, `arithmeticMean`), in the builtins table with SYN-1.
SYN-7: `the owner` is the owner's abbreviated name (`card id 1002`, `group "Nav"`), as in OpenXTalk (observed 2026-12-23); `the long owner` is its long name, `the short owner` its short name, `the abbr owner` (`abbrev`, `abbreviated`) the same as `the owner`.
An owner used as an object (`the long id of the owner of me`, `the name of the owner of the owner of me`) is found itself, not by its abbreviated name, which would be looked for in the default stack: the IDE's palettes read owners of objects in other stacks.
Not in OpenXTalk's lists, so not added: `colDelim`, `aud`, `ac`, `vc`, `ctl`, `stk` (to check in its dictionary).
NUM-14: `sum`, `median`, `variance`, `populationVariance`, `standardDeviation`, `populationStandardDeviation`, `averageDeviation`, `geometricMean`, `harmonicMean`, `ceiling`, and `floor`, with OXT-Beyond's values (observed 2026-12-23): empty items are skipped, no numbers give 0, the sample forms divide by one less than the count, and fewer than two numbers have no spread.

---

### Math functions from HyperCard 1.0 (2026-12-16)

NUM-10: `average(list)` (and `avg`) is the mean of its numbers.
NUM-11: `annuity(rate, periods)` is (1 - (1 + rate) ^ -periods) / rate, or the number of periods at a rate of 0; `compound(rate, periods)` is (1 + rate) ^ periods.
NUM-12: `exp1(x)` is e ^ x - 1 and `ln1(x)` is ln(1 + x), computed so they stay exact near 0; `ln1` needs a number above -1.
NUM-13: in `min`, `max`, and `average` each argument may be a list of numbers separated by commas (`max(tScores)`), as in HyperCard; empty items are skipped, and at least one number is needed.

### Limits (2026-12-16)

LIM-1: a script may nest parentheses, unary `not` and `-`, and blocks (`if`, `repeat`, `try`, `switch`, handlers) at most 64 levels deep together; deeper is a syntax error naming the limit, never a stack overflow (audit C-2).

### The params (2026-12-16)

HND-22: `the params` is the handler's name, then its arguments, each in double quotes and separated by commas: after a space in a message handler (`demo "2","A"`), in parentheses in a function handler (`f("red","green")`), as OXT-Beyond's Dictionary documents; before 2026-12-16 it was only the arguments joined by commas.

### Idle (2026-12-16, field note FN-3)

IDL-1: while no script runs, the engine sends `idle` to the current card every `the idleRate` milliseconds, only when a handler on its message path would receive it, not while `the lockMessages` is true, and only in hosts that ask for it (`Host::sends_idle`: the web page and the native app, not `xt run`, where an `idle` handler would keep the run from finishing).
INT-1 (maintainer, 2026-12-26): `run` answers `Paused` after `set_turn` instructions without a wait (20,000 in the page), so a host that does one thing at a time gets its turn; the page gives the browser one every 50 ms, and its clock moves, so `repeat until the milliseconds > t` ends.
  Nothing polls for the key: the browser tells the page of it. No events run and nothing is drawn meanwhile; what is clicked waits its turn, as during a `wait`.
INT-2: Command-period, or Control-period and Control-Break off macOS, ends every handler running (`Interpreter::interrupt`), without an error that `try` could catch; a sleep ends at once, a dialog or a file is answered first, and messages sent `in` some time still come. A script parked on a modal stack isn't stopped.
INT-3: `the allowInterrupts` (true at first, and until it is set) and a stack's `cantAbort` (for any handler running in it) keep a script from being stopped; the key then makes `the interrupt` true until every handler has finished.
DBG-2 to DBG-9 (2026-12-31): the engine can pause a script at a line or at `breakpoint`, step, and read and set its variables, for a host that turns debugging on, as the IDE's page does (`docs/design/debugger.md`).
  DBG-4 (2026-12-31): while one is paused, messages, typing, clicks in lists, menus, editing, and window actions for any but the debugger's stacks do nothing, and only those stacks' messages sent `in` some time come.
  DBG-5 (2026-12-31): the order of the windows is put back too, so `the topStack` isn't the Script Editor.
DBG-15 (2026-12-31, after MetaCard's messages): when a script pauses, the first of the debugger's stacks that there is, or else the library, gets `traceBreak handler, line, object, behavior`, and `traceDone` when that script has ended.
DBG-12 (2026-12-31, from OpenXTalk's Dictionary): `the executionContexts` is the handlers running, one a line, the newest last: the object's long id, the handler, the line, and a behavior's long id when it is in one. The library's and code run by `do` are left out.
DBG-13, DBG-14 (2026-12-31, as MetaCard's scripts use them): `debugDo`, `the debugContext`, `the breakpoints`, `the traceReturn` (also "into", "over", "out", our own), `the traceAbort`, and `the traceStack` work the debugger; they do nothing while it is off.
  Such a script isn't paused for the browser unless it has read `the interrupt` (maintainer, 2026-12-26).
IDL-2: `the idleRate` is 200 at first and at least 1; `the idleTicks` is the same in sixtieths of a second (12 at first), and setting either sets both.

**MetaCard IDE forms (2026-12-17, observed in OXT-Beyond; see `docs/oxt-quirks.md`):**
CHK-19: `of of` reads as one `of`.
CHK-20 (2026-12-23, observed in OXT-Beyond): a chunk's `of` may be left out before a string or a plain name that is no keyword, `char x theBits` (the maintainer's generalmusic library writes it).
SND-7 (2026-12-23): `ac` and `vc` are short for `audioClip` and `videoClip` in `play` and `stop playing`, and `stop playing videoClip <name>` takes any expression for the name.
SND-8 (2026-12-24, found by the maintainer in Safari with their Monty Python Sounds 2 stack: 8-bit sounds at 22,255 samples a second played too fast; Chrome played the same files at their length): on the page, a WAV whose samples aren't 16-bit or whose rate isn't 8,000, 11,025, 16,000, 22,050, 32,000, 44,100, or 48,000 is turned into 16-bit samples at 44,100 a second just before it plays; the clip keeps its own samples.
SND-9 (2026-12-24, asked by the maintainer): `play <audioClip> [tempo n] <notes>` plays the notes on the clip's own samples, each shifted from the sound's base note (its WAV `smpl` chunk, MED-3; middle C without one); a note longer than the sound repeats its loop, if it has one, else is silent after it; a clip that isn't a WAV of 8- or 16-bit samples plays nothing, and the result says so.
SND-10 (2026-12-24; the maintainer heard their Monty Python stacks' sounds, marked note 72, an octave too high in Safari and Firefox, and then by ear confirmed this rule with Monty Python Sounds 1: "Spam", marked 60, and the rest, marked 72, all at 22,254.55 samples a second, all sound right as built): an audioClip played with no notes plays whole as middle C, so a sound whose base note (MED-3) isn't 60 plays faster or slower than its rate; only the WAV's rate changes, and a sound with no base note plays at its rate. The Script Language Guide (1993) says notes give the pitch a sound plays at and doesn't say what pitch no notes give.
SND-11 (2026-12-24, found by the maintainer: Monty Python Sounds 1's keyboard card locked up the web page): reading `the sound` or `the movie` while one plays gives the host 10 ms before the script goes on, so a loop that waits for it (`repeat while the sound is not "done"`) sees it end; the page starts sounds, and hears that they've ended, only between the engine's runs.
SND-12 (2026-12-25, found by the maintainer with their Piano Widget demo, whose notes are 160 ms apart): the page plays a WAV of up to 20 MB with Web Audio, which starts it at once; an `<audio>` element took about 100 ms to start in WebKit, so each note was stopped by the next before it was heard. Other files (MP3, Ogg, M4A) still play in an `<audio>` element, and so may start late.
CTL-22: in an `else` block, a second `else` alone on its line is skipped, and the block goes on.
HND-23: `send <message>, <value>, ... to <object>`: the values after commas are more parameters.
`subtract <value> from <container>`: `from` ends the value (CHK-10).
`go inv`, `create inv`, `clone inv`: `inv` is short for `invisible`.
`stack field "Name"`: the stack named by a field's (or button's) text.
`menuItem <n> of <object>`, `me` included: any button's menu.
`play videoClip <name> of stack <name>`: a clip in another stack.
