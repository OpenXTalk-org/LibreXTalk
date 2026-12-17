---
name: mode
type: property
layer: object model
status: built
synonyms:
rules: WIN-2
compat: MetaCard, LiveCode, OXT
platforms: all
---

# mode

How the stack's window behaves, as OpenXTalk's number: 0 closed but still in memory, 1 an editable window, 2 a window whose `cantModify` is true, 3 modeless, 4 palette, 5 modal, 6 sheet, 7 pulldown menu, 8 popup menu, 9 option menu (WIN-2). Applies to: stacks. Read-only.

## Syntax

```syntax
the mode of <object>
```

## Examples

```xtalk
put the mode of this stack
```

```output
1
```

## Related

[`modal`](modal.command.md)
