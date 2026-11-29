---
name: menubar
type: property
layer: object model
status: built
synonyms:
rules: MNU-4
compat: LiveCode
platforms: all
---

# menubar

The name of the group of menu buttons that is the stack's menubar. Applies to: stacks.

## Syntax

```syntax
the menubar of <object>
set the menubar of <object> to <value>
```

## Examples

```xtalk
create menu "File"
put the menubar of this stack
```

```output
Menubar
```
