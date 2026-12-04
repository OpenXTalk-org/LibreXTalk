---
name: create
type: command
layer: object model
status: built
synonyms:
rules: MNU-5, OBJ-22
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

`create card` and `create stack` make the new one current.

## Examples

```xtalk
create button "OK"
put it
create background "Frame"
create field "Notes" in background "Frame"
put the owner of field "Notes"
```

```output
button id 3 of card id 2 of stack "Untitled"
background id 4 of stack id 1
```

## Related

[`delete`](delete.command.md), [`button`](button.object.md)
