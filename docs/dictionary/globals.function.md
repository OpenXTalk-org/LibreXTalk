---
name: globals
type: function
layer: engine
status: built
synonyms: globalNames
rules: LST-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# globals

The global variables declared so far, separated by commas, as each was first written.

## Syntax

```syntax
the globals
```

## Examples

```xtalk
global gCount, gName
put the globals
```

```output
gCount,gName
```

## Related

[`global`](global.command.md), [`commandNames`](commandNames.function.md)
