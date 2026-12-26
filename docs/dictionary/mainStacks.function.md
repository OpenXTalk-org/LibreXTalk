---
name: mainStacks
type: function
layer: engine
status: built
synonyms: windows, stacks
rules: LST-1, LST-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# mainStacks

`the mainStacks` names every main stack in memory, open or not, one per line, in the order they were made or loaded; substacks are left out. `the windows` names the open stacks' windows, front to back. `the stacks` gives the file of every stack in memory, a line for each, substacks with their main stack's file (LST-3); a stack never saved is an empty line.

## Syntax

```syntax
the mainStacks
the windows
the stacks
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
