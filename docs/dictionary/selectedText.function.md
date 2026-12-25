---
name: selectedText
type: function
layer: engine, backend
status: built
synonyms: selectedChunk, selectedLine, selectedLines, selectedField, hilitedText
rules: SEL-2, SEL-3, SEL-10, SEL-16, SEL-17, LFD-3
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# selectedText

What is selected in a field: the text, where it is, its line, and its field.

## Syntax

```syntax
the selectedText, the hilitedText
the selectedChunk
the selectedLine, the selectedLines
the selectedField
the selectedLine of <menu button>
the selectedText of <menu button>
```

## Description

Of a [list field](listBehavior.property.md), they tell its chosen lines (LFD-3): the lines' text, and `line 2 to 4 of field 1`. With no `of`, the list field clicked last, when no text is selected.

Of a menu button, they tell its last chosen item (SEL-10), as in LiveCode and OpenXTalk: `the selectedLine of button "Voices"` is `line 3 of button id 12`, so `word 2` of it is the item's number, and `the selectedText` is the item. Both are empty before anything is chosen. A `menuPick` handler can use them as well as its parameter.

| function | example |
|---|---|
| `the selectedText` | `two` |
| `the selectedChunk` | `char 5 to 7 of field 1` |
| `the selectedLine` | `line 1 of field 1` |
| `the selectedField` | `field 1` |

A selection comes from `select`, `find`, or the person (a web page tells the engine as they select). A field that is not the card's own is named by its id (`field id 7`), so the text always works as a reference. Empty when nothing is selected.

A selection over several lines gives them all: `line 1 to 3 of field 1` (SEL-16). `the selectedLines` is the same as `the selectedLine`, and `the hilitedText` as `the selectedText` (SEL-17); OpenXTalk has both names.

## Examples

```xtalk
create field "F"
put "one two three" into field "F"
select word 3 of field 1
put the selectedText && the selectedChunk
```

```output
three char 9 to 13 of field 1
```

## Related

[`select`](select.command.md), [`foundText`](foundText.function.md)
