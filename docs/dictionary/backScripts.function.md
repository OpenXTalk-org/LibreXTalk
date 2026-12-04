---
name: backScripts
type: function
layer: engine
status: built
synonyms:
rules: LIB-8
compat: LiveCode
platforms: all
---

# backScripts

The objects whose scripts were inserted into the back of the message path.

## Syntax

```syntax
the backScripts
```

## Description

Each line is an object's long id. The first one gets messages first.

## Examples

```xtalk
create button "B"
insert the script of button "B" into back
put the number of lines of the backScripts
```

```output
1
```

## Related

[`frontScripts`](frontScripts.function.md), [`insert script`](insert-script.command.md)
