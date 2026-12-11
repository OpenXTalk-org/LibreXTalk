# Arrays, lists, and dictionaries

A technical note: how libreXTalk stores and reads collections of values, and how other xTalks do it.
For how to use them, see the dictionary: [`array`](../dictionary/array.keyword.md), [`is strictly`](../dictionary/is-strictly.operator.md), [`as`](../dictionary/as.operator.md), [`is a`](../dictionary/is-a.operator.md), [`keys`](../dictionary/keys.function.md), [`split`](../dictionary/split.command.md).

*Written 2026-12-11. Sources are at the end; where a claim about another dialect hasn't been checked against its documentation or a running copy, it says so.*

## In libreXTalk

There is one kind of collection, the **array**: text keys to values, nested freely.
Two ways of using it have names, as in LiveCode 11 and OXT-Beyond:

| | A sequence (a list) | A dictionary |
|---|---|---|
| Keys | 1, 2, 3, ... N | anything |
| Literal | `["red", "green"]` | `{"name": "Ada", "age": 36}` |
| Made with | `[...]`, `split`, `as a sequence`, a JSON array | `{...}`, `as a dictionary`, a JSON object |
| Read | `tList[2]`, `element 2 of tList`, `element -1 of tList` | `tDict["name"]` |
| Other name | a **list** (`is a list`, `as a list`) | |
| As JSON | `[...]` | `{...}` |

Rules every array follows:

- **Keys ignore case** and keep the spelling they were first stored with: `a["Name"]` and `a["NAME"]` are one element (VAL-11).
- **`a[1]` and `a["1"]` are the same element.** A number written another way (`01`, `1.0`) is a different, text key.
- **Keys come back in the order they were added** (ARR-14), through `the keys`, `repeat for each`, `combine` and JSON.
- **An array used as text is empty** (VAL-12), and reading an element that isn't there gives empty.
- **Arrays are values:** putting one into another variable, or passing it to a handler, copies it (VAL-13). The copy is made only when one of them changes, so passing a large array costs nothing.

### Telling them apart

Every array remembers how it was made: as a sequence, as a dictionary, or neither (ARR-15).
Two kinds of question read it differently:

- **`is strictly a sequence` / `a dictionary`** asks how it was made: `{"1": "a"}` is strictly a dictionary, though its keys are 1 to N. An array built element by element has no mark, so its keys decide.
- **`is a sequence` / `a dictionary` / `a numeric sequence`** asks about the keys only (ARR-16). Every array with elements is a dictionary; one keyed 1 to N is also a sequence; one keyed by whole numbers with no gaps, from any start (`0, 1, 2` or `-1, 0, 1`), is a numeric sequence.

`as a sequence`, `as a dictionary` and `as an array` set or clear the mark; `as a sequence` refuses an array whose keys aren't 1 to N.
The mark never changes how elements are found, and two arrays with the same keys and values are equal whatever their marks.
It matters for JSON: `{"1": "a"}` read from JSON and written back stays an object, and an empty `[]` stays a list.

### How they're stored

The goal (maintainer, 2026-12-11): lists as plain lists, and dictionaries as quick to search as possible.

- An array is **one list of entries in the order they were added**, each the key as written and its value.
- **While the keys are exactly 1 to N,** an element is found by its number, straight from the list: no hashing, and no memory beyond the list.
  Adding key N + 1 keeps it that way, so a list built in a loop never needs more.
- **The first other key** (a name, a gap, a 0) builds a **hash index**: each key, in lowercase, to its place in the list.
  Finding a key then takes the same time however big the array is.
- Removing an element keeps the others in order and updates the places after it; an array emptied starts over as a list.

Measured in a release build on 2026-12-11, 100,000 stores and reads took 355 ms for a list (675 ms with the sorted map used before) and 379 ms for a dictionary (406 ms before).
The code is `Array` in `crates/xt-core/src/value.rs`.

## Across xTalks

HyperCard had no arrays, so each later xTalk solved structured data its own way.
They fall into three groups.

### Text and chunks

HyperTalk (HyperCard) and SuperTalk (SuperCard) keep everything as text and reach into it with chunks: `item 2 of line 4 of tData`.
Finding line 1,000 means counting 999 line breaks first, so the time grows with the text.
*From the maintainer's comparison, not checked:* MediaTalk (Oracle Media Objects) also relied on chunks, plus its spreadsheet object and database result sets.

### Declared arrays

*From the maintainer's comparison, not checked:*

- **ToolBook's OpenScript** declares arrays with their sizes (`local myArray[10]`, `local grid[5][5]`), counted from 1.
- **HyperNext** keeps chunks for text, and has commands for numbered arrays (`ArrayCreate`, `ArraySet`, `ArrayValueFN(name, index)`), which can't be nested in one line.

### Lists and dictionaries

- **MetaTalk, Transcript, LiveCode, and OpenXTalk** have one array type: a variable becomes an array when a key is stored in brackets (`put "Apple" into tFruit["red"]`), with no declaration, and arrays nest (`tFruit["red"]["variety"]`).
  Keys are text, and the order of `the keys` isn't promised: OXT-Beyond 9.7.1 gave keys added as `z, a, m, 10, 2` back as `z, a, 10, 2, m` (observed 2026-12-11).
  `split` and `combine` convert between arrays and delimited text.
- **LiveCode 11 and OXT-Beyond** keep that one type but mark arrays as sequences or dictionaries, with `[...]` and `{...}` literals, `is strictly a sequence`, `as a sequence` and `is a numeric sequence`, as their dictionaries describe.
  The OXT-Beyond 9.7.1 engine installed here takes the checks and conversions, but not yet the literals (observed 2026-12-11).
  libreXTalk follows this design, and matches all 15 cases tried in OXT-Beyond.
- **SenseTalk** (Eggplant) has two types: lists `[a, b, c]` and property lists `{name: "Alice"}`.
  Its reference (read 2026-12-11) checks them with `is a list` and `is a propertyList`, converts with `as a list` and `as a property list`, and reaches into a list by position with `item` (`item 2 of myList`, `item -1`, `items 2 to 4`, `the last item`), not with brackets; `put 99 into item 5 of numbers` pads the list with empty items, and `insert`, `delete item`, `push` and `pop` change it.
  *From the maintainer's comparison, not checked:* property lists keep their insertion order, and `each` expressions filter lists (`each item of myList where it > 5`).
- **xTalk Builder** (LiveCode Builder, for widgets and libraries) has two types, `List` ("a sequence of any values") and `Array` ("a mapping from strings to values"), and `[...]` list literals, per its Language Reference (read 2026-12-11). A list's members are reached with `element <n> of <list>`; that guide doesn't describe the list operations, which are documented only in its source files, so libreXTalk's `element` follows its own chunk rules.
- **Lingo** (Director) has linear lists `[10, 20, 30]` and property lists `[#name: "Box", #x: 100]`.
  *From the maintainer's comparison, not checked:* the keys are usually symbols (`#name`), stored once and compared quickly; property lists keep their order and can be read by key or by position (`getPropAt`).
- **OpenXION** *(from the maintainer's comparison, not checked)* has separate lists and dictionaries with literals.

### Side by side

| | Collections | Declared? | Reading | Key order |
|---|---|---|---|---|
| HyperTalk, SuperTalk | text and chunks | no | `item 2 of line 1 of t` | the text's |
| ToolBook OpenScript* | arrays with sizes | yes | `a[1][2]` | by number |
| HyperNext* | text and numbered arrays | yes (`ArrayCreate`) | `ArrayValueFN(a, 1)` | by number |
| LiveCode 9, OpenXTalk | one associative array | no | `t["key"][1]` | none promised |
| LiveCode 11, OXT-Beyond | one array, marked as sequence or dictionary | no | `t["key"]`, `[...]`, `{...}` | none promised |
| xTalk Builder | `List` and `Array` | yes (typed variables) | `element 1 of x`, `x["key"]` | none promised* |
| SenseTalk | lists and property lists | no | `item 1 of x`, `x.key` | kept* |
| Lingo | linear and property lists | no | `x[1]`, `x[#key]` | kept* |
| **libreXTalk** | one array, marked as sequence (list) or dictionary | no | `t["key"]`, `element 1 of t`, `[...]`, `{...}` | the order added |

\* from the maintainer's comparison, or not described in the documentation read.

### Where libreXTalk stands

- **One type, as OpenXTalk:** scripts written for OpenXTalk run unchanged, and nothing needs declaring.
- **Lists and dictionaries told apart, as LiveCode 11:** so JSON, and later the foreign function interface, can hand a list or a record to code that needs one.
- **Order kept, as SenseTalk and Lingo:** no OpenXTalk script can depend on an order, so keeping one breaks nothing, and a list or a dictionary written out comes back as it was written.

## Not built yet

- **A chunk of an element as a target:** `put "x" into char 1 of element 2 of tList` (reading it works).
- **SenseTalk's `property list`** as another name for a dictionary.
- **`the sequencesAsLists`**, which only matters for xTalk Builder widgets.

## Sources

- The maintainer's comparison of array handling across dialects, "xTalk Arrays" (2026), the basis of the *not checked* claims above.
- SenseTalk reference, Eggplant Functional 26.4 (docs.eggplantsoftware.com: Lists, Property Lists, Chunk Syntax, Miscellaneous Operators), read 2026-12-11.
- LiveCode Builder Language Reference (the guide in LiveCode's `docs/guides`, documentation only), read 2026-12-11.
- The OXT-Beyond 0.2.8-dp.3 dictionary (`is strictly`, `as`, `is a`, array literals), read 2026-12-11.
- OXT-Beyond 9.7.1, observed 2026-12-11 (`docs/oxt-quirks.md`).
