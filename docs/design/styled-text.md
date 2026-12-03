# Styled text in fields (design draft, 2026-12-02)

Fields hold styled text, as in HyperCard (fonts, sizes, and styles per run of
characters) and LiveCode (also colors and links), so that scripts can style
words and lines, and stacks keep their formatting when they are saved,
opened, or imported. Names follow LiveCode's documentation as remembered;
check against OXT's documentation (CLEANROOM.md: docs only).

## Model (STY-1)

- A field's `text` stays its plain text: what `put`, chunks, `find`, and
  every text function see. Styling is kept beside it, in the field's style
  runs: consecutive characters with the same attributes.
- Attributes per run: `textFont`, `textSize`, `textStyle` (a set of `bold`,
  `italic`, `underline`, `strikeout`, `box`, `threeDBox`, `link`,
  `condensed`, `expanded`; `plain` is none), `foreColor` (`textColor`),
  `backColor`, `linkText`, and `textShift` (negative raises, positive
  lowers). An unset attribute means the field's own (`the textFont of
  field 1`), and from there the usual inheritance.
- A field with no styled run has no runs at all, so plain fields cost
  nothing.

## Keeping styles when text changes (STY-2)

Every change to a field's text (a `put` into the field or a chunk of it,
`replace`, typing in the page) is compared with the old text: the
characters before and after the changed part keep their styles, and new
text takes the style of the character just before it, as typing does (the
first character's style at the very start). `put x into field 1` keeps
only the styles of what x shares with the old text at its start and end.
Provisional: LiveCode's exact rule for whole replacements is to check.

## Chunk properties (STY-3)

```
set the textStyle of word 2 of field "Notes" to "bold,italic"
set the textColor of line 3 of field 1 to "red"
put the textFont of char 5 of field 1
```

- Read: the attribute if the whole chunk has the same one, empty when the
  chunk doesn't set it (it shows the field's), `mixed` when it varies.
- Set: the attribute for every character of the chunk; empty (or `plain`
  for `textStyle`) removes it.
- A chunk of something that isn't a field has no styles: an error.

## Forms (STY-4 to STY-7)

- `the htmlText of field` / `of <chunk> of field` (STY-4), read and set: one
  `<p>` per line, with `<b>`, `<i>`, `<u>`, `<strike>`, `<box>`,
  `<threedbox>`, `<condensed>`, `<expanded>`, `<sub>`/`<sup>` for
  `textShift`, `<a href>` for links, `<font face size color bgcolor>`.
  Reading accepts more (`<strong>`, `<em>`, `<s>`, `<br>`, entities) and
  ignores unknown tags. This is not the browser part's `htmlText` (5.19).
- `the styledText` (STY-5), read and set: LiveCode's array form, as
  remembered: one entry per paragraph (line), keys 1 to n; each holds
  `runs`, an array of the paragraph's style runs, keys 1 to n, each with
  its `text` and its `style`, an array of the attributes the run sets
  (`textFont`, `textSize`, `textColor`, `backgroundColor`, `linkText`,
  `textShift`, and `textStyle` as an array of style names, each `true`).
  Paragraph styles (`textAlign` per line and the like) come later, in the
  paragraph's own `style`.
- `the RTFText` (STY-6) and `the markdownText`, GitHub-flavored Markdown
  (STY-7).

## Stack files and the page

- `.xtstack.html` writes a styled field's lines as its htmlText `<p>`
  elements, which a browser shows styled; plain fields stay as before.
- The page draws a styled field as an editable block (`contenteditable`)
  instead of a `<textarea>`; the engine gives it the field's html.
- OXT import keeps the style runs the format stores (fonts, sizes, styles,
  colors, links) (OXT-11).

## Steps

1. Engine model, STY-2, chunk properties, `htmlText`, `styledText`, saving
   and opening.
2. The page draws and edits styled fields (built: STY-8).
3. OXT import of style runs (built: OXT-11).
4. `RTFText`, Markdown (built: STY-6, STY-7).
