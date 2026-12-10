---
name: mainStacks
type: function
layer: engine
status: built
synonyms: windows
rules: LST-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# mainStacks

`the mainStacks` names every main stack in memory, open or not, one per line, in the order they were made or loaded; substacks are left out. `the windows` names the open stacks' windows, front to back.

## Syntax

```syntax
the mainStacks
the windows
```

## Examples

```xtalk
create stack "Alpha"
create stack "Beta"
set the mainstack of stack "Beta" to "Alpha"
put "Beta" is among the lines of the mainStacks
put line 1 of the windows
```

```output
false
Beta
```

## Related

[`openStacks`](openStacks.function.md), [`mainstack`](mainStack.property.md)
