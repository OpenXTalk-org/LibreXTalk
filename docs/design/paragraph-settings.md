# Settings of single lines in fields (2026-12-25)

`firstIndent`, `leftIndent`, `rightIndent`, `spaceAbove`, and `spaceBelow` of
one line of a field, as OpenXTalk has them (it calls such a line a
paragraph), and `firstIndent` of a whole field. The rules are PAR-1 to PAR-6
in `docs/claude/04b-player-browser-and-data.md`.

## What was observed (OXT-Beyond 9.7.1, 2026-12-25)

- Only `firstIndent` belongs to a field too (0 at first). `leftIndent`,
  `rightIndent`, `spaceAbove`, `spaceBelow`, `listStyle`, `listDepth`, and
  `listIndent` of a field are "object does not have this property".
- A line's value is empty until set; `effective` gives the field's
  `firstIndent` or 0; lines that differ give `mixed`. Any character stands
  for its line, a return for the line it ends.
- 2.6 becomes 3; text and numbers beyond 16 bits are errors; indents may be
  negative; a negative space becomes 0.
- Drawn from the field's margin: the first row at `leftIndent + firstIndent`,
  the rows it wraps to at `leftIndent`. `spaceBelow` and the next line's
  `spaceAbove` add up.
- Editing: as PAR-3 says, checked for a split, a join, a deleted line, and
  text put before, after, and into lines.

## The model

`Runs` in `styles.rs` holds both the character runs (`chars`) and one style
per line (`lines`, trailing empty ones dropped). Everything that already
carries runs (a card's own text of a background field, copies, the forms,
saving) so carries the line settings, with no second path to keep in step.

`Runs::adjust` compares the texts, as for characters (STY-2). Lines are
compared as wholes first: comparing only characters would take the `a` left
of `avocado` for that of a deleted `apple`, with its settings.
The trade-off: two texts can't always say which edit was made. A line
inserted between two takes the settings of the one before, as Return at a
line's end does; `put "x" & return before line 3` gives line 3's in
OpenXTalk. Telling the engine each edit's place would settle it, at the cost
of a second path for every command that changes a field.

## The page

A `<textarea>` can't indent one line, so a field with settings is drawn as a
styled field (STY-8), each line in a block of its own. The block holds the
line's return, which draws nothing at a block's end, so the text and every
offset in it stay as they are in a plain styled field.
Indents are margins (which may be negative) and `text-indent`; spaces are
padding, which adds up where margins would merge.

## OpenXTalk's stack format

A field's `firstIndent` is a signed word after its margins. A line with
settings has tag 26 where a plain one has 12: its text, a length, then a word
of flags and the values, in this order, each there if its flag is set:

| Flag bit | Setting | Value |
|---|---|---|
| 0, 1, 11, 12, 14 | textAlign, listStyle and listDepth, hGrid, vGrid, dontWrap | one word for all |
| 9 | borderWidth | a byte |
| 2, or 10 | firstIndent, or listIndent in its place | a signed word |
| 3, 4 | leftIndent, rightIndent | a signed word each |
| 5, 6 | spaceAbove, spaceBelow | a word each |
| 7 | tabStops | a count, then a word each |
| 8, 13 | backgroundColor, borderColor | four bytes each |
| 15 | padding | a byte |
| none | hidden, tabAlign | a word after all the rest |

Assumed, not seen: files older than format 7000 order them the same way.

## Left out

`listStyle`, `listDepth`, and `listIndent`: the model would hold them as they
are, but they need markers drawn and numbered by depth, and htmlText writes
them as nested `<ul>` and `<ol>` around the paragraphs, which is a form of
its own to write and read. Alignment, borders, colors, tab stops, and
`hidden` of single lines are separate work too. Importing them leaves a note.
