---
name: create
type: command
layer: object model
status: built
synonyms:
rules: MNU-5, OBJ-22, OBJ-29
compat: HyperCard, LiveCode
platforms: all
---

# create

Makes a new object, or a menu. The reference to a new object goes in `it`.

## Syntax

```syntax
create [invisible] <kind> [<name>] [in <object>]
create menu <name>
create folder <path>
```

## Description

`create folder tPath` makes a folder and any missing folders above it, through the program (URL-5): `xt` uses the disk, and a web page can't. It needs the same permission as writing a file.

`create invisible button "x"` makes the object with its `visible` false (OBJ-22).

`create card` and `create stack` make the new one current. A new card has the current card's background; `create card "Two" in background "Other"` gives it another (OBJ-29).

## Examples

```xtalk
create button "OK"
put it
create field "Notes" in this background
put the owner of field "Notes"
```

```output
button id 3 of stack id 1
background id 1 of stack id 1
```

## Related

[`delete`](delete.command.md), [`button`](button.object.md)
