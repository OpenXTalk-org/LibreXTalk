---
name: embed font file
type: command
layer: core syntax, standard library
status: built
synonyms: remove font file
helpers: xtEmbedFont, xtRemoveFont, xtFontKind
rules: FNT-10
compat: libreXTalk
platforms: all
---

# embed font file

Keeps a font in a stack, so its text looks right on a computer that doesn't have the font. `remove font file` takes it out.

## Syntax

```syntax
embed font file <path> [in <stack>]
remove font file <file name> [from <stack>]
```

## Description

The font file (`.ttf`, `.otf`, or `.ttc`) is saved with the stack; without `in` and a stack, this stack. Wherever the stack is open, in the page and in apps too, the font is in [`the fontNames`](fontNames.function.md) and any `textFont` can name it, with nothing to run. It goes when the stack leaves memory.

A file that can't be read or isn't a font is an error. Embedding a file of the same name replaces the one there. The stack file grows by about a third more than the font's size.

Many fonts' licenses say whether they may be given to others this way, so check first. When the font itself is marked as not to be embedded without its maker's permission, it is embedded and `the result` says so.

The fonts are the stack's custom property set `xtFonts`, so `the customKeys["xtFonts"] of this stack` lists them.

To use a font without keeping it in a stack, see [`start using font file`](start-using-font-file.command.md).

## Examples

```xtalk
remove font file "Runes.ttf" from this stack
put the result
```

```output
The stack has no font file Runes.ttf
```

```xtalk norun
embed font file "fonts/Runes.ttf" in this stack
set the textFont of field "Story" to "Runes"
save this stack
```

## Related

[`start using font file`](start-using-font-file.command.md), [`embed`](embed.command.md), [`the fontNames`](fontNames.function.md)
