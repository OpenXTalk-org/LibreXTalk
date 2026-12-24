---
name: pseudoFonts
type: property
layer: engine
status: built
synonyms:
rules: FNT-5, FNT-4
compat: libreXTalk
platforms: all
---

# pseudoFonts

Which fonts each font named for its use stands for: what `(Menu)`, `(Text)`, `(System)`, and the others draw in.

## Syntax

```syntax
the pseudoFonts
the pseudoFonts[<use>]
set the pseudoFonts[<use>] to <fonts>
set the pseudoFonts to <array>
```

## Description

A font named for its use, such as `(Menu)`, asks for the font this system uses for menus rather than naming one ([`fontNames`](fontNames.function.md) lists them). By default each is the system's own font. The pseudoFonts lets a stack choose them instead, with nothing built in for one system or another.

Its keys are the uses: `Default`, `Menu`, `Message`, `Styled Text`, `System`, `Text`, and `Tooltip`, in any case, with or without their parentheses; any other key is an error. Each value is a list of fonts separated by commas, tried in order: the first one this computer has is drawn, then stand-ins of the first one's kind, then the system's own (FNT-5). Empty is the system's font.

`the pseudoFonts` gives every use, with its fonts or empty. Setting it to an array sets every use at once; setting it to empty gives each use back to the system.

`the textFont` and `the effective textFont` still give the name, such as `(Menu)`: it becomes fonts only when the text is drawn, so a stack saved with it looks right wherever it is opened. The pseudoFonts belongs to the program, not to a stack: set it in a stack's `startUp` or `openStack` handler. Each use draws at the size of its object; sizes by use are left to themes.

## Examples

```xtalk
set the pseudoFonts["Menu"] to "Lucida Grande, Helvetica Neue"
set the pseudoFonts["(text)"] to "Monaco, Menlo"
put the pseudoFonts["Menu"]
```

```output
Lucida Grande, Helvetica Neue
```

## Related

[`fontNames`](fontNames.function.md), [`textFont`](textFont.property.md)
