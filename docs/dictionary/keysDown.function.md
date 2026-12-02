---
name: keysDown
type: function
layer: engine, backend
status: built
rules: KEY-4
compat: LiveCode
platforms: all
---

# keysDown

The keys held down right now, as numbers separated by commas.

## Syntax

```syntax
the keysDown
```

## Description

A character key gives its character's number (`97` for A, in lowercase); other keys give the X11 key numbers LiveCode reports, as remembered: Shift 65505, Control 65507, Command (Meta) 65511, Option (Alt) 65513, Return 65293, Escape 65307, the arrow keys 65361 to 65364 (left, up, right, down). Empty when no key is held or there is no backend. The numbers are Provisional: to check against OpenXTalk.

## Examples

```xtalk
put "[" & the keysDown & "]"
```

```output
[]
```
