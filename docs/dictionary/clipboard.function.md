---
name: clipboard
type: function
layer: object model
status: built
synonyms:
rules: CPY-3, CPY-4
compat: HyperCard, LiveCode
platforms: all
---

# clipboard

What the clipboard holds; and, as a container, where `put` places text on it.

## Syntax

```syntax
the clipboard
put <text> into | before | after the clipboard
```

## Description

`the clipboard` is `objects` after objects were copied or cut, `text` after text was put on it, else `empty`, as in LiveCode.

`put "Hi" into the clipboard`, as HyperCard stacks write it, puts text on the clipboard; `before` and `after` add to the text there (CPY-4). It is the same text as [`the clipboardData`](clipboardData.property.md)`["text"]`. The clipboard holds one thing: copying objects replaces the text, and putting text replaces copied objects. The engine keeps the text; a web page also puts it on the system's clipboard where the browser allows it.

## Examples

```xtalk
put the clipboard
put "Hello" into the clipboard
put ", world" after the clipboard
put the clipboard && the clipboardData["text"]
```

```output
empty
text Hello, world
```

## Related

[`copy`](copy.command.md), [`paste`](paste.command.md), [`clipboardData`](clipboardData.property.md)
