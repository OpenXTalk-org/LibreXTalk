---
name: there is
type: operator
layer: core syntax, object model
status: built
synonyms: there is a, there is no, there is not a
rules: OBJ-20, OBJ-45
compat: HyperCard, LiveCode
platforms: all
---

# there is

True when an object exists (`there is a`), or doesn't (`there is no`), instead of the error a missing object would give.

## Syntax

```syntax
there is a | an | no <object>
there is not a <object>
there is a | no file | folder | directory <path>
there is a | no process <name>
```

## Description

`there is a process` checks whether a process opened with `open process` is among `the openProcesses` (OBJ-45). A chunk is not an object: `there is a line 1 of tText` is false, and `there is no line 1 of tText` true, even when the line is there, as in OpenXTalk 9.7.1 (checked 2026-12-11); a chunk of a field stands for the field. To ask whether a chunk has anything in it, compare it with `empty`.

## Examples

```xtalk
create button "OK"
put there is a button "OK"
put there is no card 99
```

```output
true
true
```
