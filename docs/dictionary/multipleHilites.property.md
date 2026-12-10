---
name: multipleHilites
type: property
layer: object model, backend
status: built
synonyms: multipleLines, nonContiguousHilites, toggleHilites
rules: LFD-1, LFD-4
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# multipleHilites

How many lines of a [list field](listBehavior.property.md) can be chosen at once, and how. Applies to: fields.

## Syntax

```syntax
set the multipleHilites of <field> to {true | false}
set the nonContiguousHilites of <field> to {true | false}
set the toggleHilites of <field> to {true | false}
```

## Description

All three are false at first: a click chooses one line, and the line chosen before is let go.

- `multipleHilites` (HyperCard 2.2's `multipleLines`): Shift-click chooses every line from the first chosen line to the clicked one.
- `nonContiguousHilites`: Command-click (Control-click on Windows and Linux) adds the clicked line, or takes it away, leaving the others chosen.
- `toggleHilites`: a plain click adds the clicked line or takes it away. Setting it true sets the other two true as well; setting it false leaves them as they are.

## Examples

```xtalk
create field "Tags"
set the toggleHilites of field "Tags" to true
put the multipleHilites of field "Tags" && the nonContiguousHilites of field "Tags"
```

```output
true true
```

## Related

[`listBehavior`](listBehavior.property.md)
