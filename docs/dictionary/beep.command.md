---
name: beep
type: command
layer: host
status: built
synonyms:
rules: SND-1
compat: HyperCard, LiveCode
platforms: all
---

# beep

Sounds the alert sound, once or several times.

## Syntax

```syntax
beep [<times>]
```

## Description

The terminal rings its bell; a web page plays a short tone (browsers only allow sound after the person has clicked or typed in the page). A host without sound stays quiet and the script goes on.

## Examples

```xtalk
beep 2
put "done"
```

```output
done
```
