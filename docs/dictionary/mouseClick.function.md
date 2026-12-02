---
name: mouseClick
type: function
layer: engine, backend
status: built
rules: EVT-4
compat: HyperCard, LiveCode
platforms: all
---

# mouseClick

`true` if the person has clicked since the current event began, else `false`.

## Syntax

```syntax
the mouseClick
```

## Description

A handler can loop until the person clicks, for example `wait until the mouseClick`. Reading it uses up the click, so the next read is `false` until another click. A click that started the current event (the `mouseUp` being handled) does not count.

## Examples

```xtalk
put the mouseClick
```

```output
false
```
