---
name: textFont
type: property
layer: object model
status: built
synonyms:
rules: FNT-3, FNT-4, EFF-2, EFF-7
compat: HyperCard, LiveCode
platforms: all
---

# textFont

The font family. Applies to: buttons, fields. A chunk of a field's text can have its own (STY-3): `set the textFont of word 2 of field 1 to ...`; reading a chunk gives empty when it doesn't set one and `mixed` when it varies.

A font name of more than one word needs quotes: `set the textFont to New York` is an error that says so (FNT-3), as unquoted words would otherwise be read as variables. HyperCard read the rest of the line as the name; old stacks that rely on that keep the script as text, with a note, until it is quoted.

## Syntax

```syntax
the textFont of <object>
set the textFont of <object> to <value>
the textFont of <chunk> of <field>
set the textFont of <chunk> of <field> to <value>
```

A new object has none of its own (EFF-7, as in OpenXTalk), so `the effective textFont` inherits it from the object's groups, card, background, and stack ([`effective`](effective.keyword.md)), and the page draws the object in that font.

A font may be named for its use, as [`fontNames`](fontNames.function.md) lists them: `(Menu)`, `(Text)`, `(System)`, and the others are the system's own font for that use (FNT-4). `(Default)` is the font for the kind of control: unlike empty, it is the object's own, so its owner's font doesn't show through. [`the pseudoFonts`](pseudoFonts.property.md) chooses the fonts each use draws in (FNT-5).

## Examples

```xtalk
create field "F"
set the textFont of field "F" to "Georgia"
put the textFont of field "F"
```

```output
Georgia
```
