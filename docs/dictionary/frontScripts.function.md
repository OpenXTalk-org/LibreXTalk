---
name: frontScripts
type: function
layer: engine
status: built
synonyms:
rules: LIB-8
compat: LiveCode
platforms: all
---

# frontScripts

The objects whose scripts were inserted into the front of the message path.

## Syntax

```syntax
the frontScripts
```

## Description

Each line is an object's long id. The first one gets messages first.

## Examples

```xtalk
create button "B"
insert the script of button "B" into front
put the number of lines of the frontScripts
```

```output
1
```

## Related

[`backScripts`](backScripts.function.md), [`insert script`](insert-script.command.md)
