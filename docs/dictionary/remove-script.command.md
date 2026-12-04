---
name: remove script
type: command
layer: engine
status: built
synonyms:
rules: LIB-8
compat: LiveCode
platforms: all
---

# remove script

Takes a script that `insert script` added off the message path.

## Syntax

```syntax
remove the script of <object> from front
remove the script of <object> from back
```

## Description

The object keeps its script, and its own place on the path.

## Examples

```xtalk
create button "B"
insert the script of button "B" into front
remove the script of button "B" from front
put the number of lines of the frontScripts
```

```output
0
```

## Related

[`insert script`](insert-script.command.md)
