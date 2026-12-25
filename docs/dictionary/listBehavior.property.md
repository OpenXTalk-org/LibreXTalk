---
name: listBehavior
type: property
layer: object model, backend
status: built
synonyms: autoSelect, hilitedLine, hilitedLines
rules: LFD-1, LFD-2, LFD-3, LFD-4, LFD-5
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# listBehavior

Makes a locked field a list: clicking a line chooses it and hilites the whole line. `the hilitedLine` is the chosen lines' numbers. Applies to: fields.

## Syntax

```syntax
set the listBehavior of <field> to {true | false}
set the hilitedLine of <field> to <line numbers>
the hilitedLine of <field>
```

## Description

Setting it to true also locks the field (its `lockText` becomes true), as in OpenXTalk. A script can unlock it again; an unlocked field is edited as text. `autoSelect` is HyperCard 2.2's name for it. A list can't wrap, so setting the listBehavior sets the `dontWrap` true too.

`the hilitedLine` (or `hilitedLines`) is the chosen lines' numbers, separated by commas, in order: `1,4`. A script can set it, even to none (empty). With [`multipleHilites`](multipleHilites.property.md), more than one line can be chosen.

A click on a line chooses it, then sends `selectionChanged`, then `mouseUp` when the button is let go. A click below the last line changes nothing and sends `mouseRelease` instead of `mouseUp`. The Up and Down arrow keys move the choice. With the field's [`autoHilite`](autoHilite.property.md) false, clicks choose nothing.

`the selectedText of <field>` is the chosen lines' text, one on each line; `the selectedLine of <field>` is `line 2 of field 1`, or `line 2 to 4 of field 1` from the first chosen line to the last. With no `of` they tell the list field clicked last, when no text is selected.

## Examples

```xtalk
create field "Fruit"
put "Apple" & return & "Pear" & return & "Plum" into field "Fruit"
set the listBehavior of field "Fruit" to true
set the hilitedLine of field "Fruit" to 2
put the selectedText of field "Fruit"
put the selectedLine of field "Fruit"
```

```output
Pear
line 2 of field 1
```

## Related

[`multipleHilites`](multipleHilites.property.md), [`selectedText`](selectedText.function.md), [`lockText`](lockText.property.md)
