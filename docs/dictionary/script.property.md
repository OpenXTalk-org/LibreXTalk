---
name: script
type: property
layer: object model
status: built
synonyms:
rules: PRP-4
compat: HyperCard, LiveCode
platforms: all
---

# script

The object's script: handlers (and script locals), compiled when set. Plain text only. Applies to: every object.

## Syntax

```syntax
the script of <object>
set the script of <object> to <value>
```

## Description

A syntax error is reported when the script is set, and the old script stays. Setting it to an array is an error.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on mouseUp; put hi; end mouseUp"
send mouseUp to button "B"
```

```output
hi
```
