---
name: menubar
type: property
layer: object model
status: built
synonyms:
rules: MNU-4, STA-6
compat: LiveCode
platforms: all
---

# menubar

The name of the group of menu buttons that is the stack's menubar. Applies to: stacks. In a native app on macOS and Linux, it is the system's menu bar.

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
