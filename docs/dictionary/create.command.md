---
name: create
type: command
layer: object model
status: built
synonyms:
rules: MNU-5, OBJ-22, OBJ-44, OXT-9, WID-3, TPL-3, WIN-38
compat: HyperCard, LiveCode
platforms: all
---

# create

Makes a new object, or a menu. The reference to a new object goes in `it`.

## Syntax

```syntax
create [invisible] <kind> [<name>] [in <object>]
create widget [<name>] as <widget kind> [in <object>]
create menu <name>
create folder <path>
```

## Description

`create folder tPath` makes a folder and any missing folders above it, through the program (URL-5): `xt` uses the disk, and a web page its own file store, which has folders as a disk does (VFS-1). It needs the same permission as writing a file. One that can't be made leaves "can't create that directory" in `the result`, as OpenXTalk does, and the script goes on (URL-10).

`create invisible button "x"` makes the object with its `visible` false (OBJ-22).

The name may be any expression: `create graphic "Screen " & tN` (OBJ-44). It ends at `in` or `as`.

`create card` and `create stack` make the new one current.

A new stack opens centered in the screen's working area, or at its top left if it doesn't fit (WIN-38); set its `rect` or `loc` right after to put it elsewhere.

A new object gets what its kind's template set: `set the style of the templateButton to "checkbox"` before `create button` makes a checkbox (TPL-3, [`templateButton`](templateButton.object.md)).

`create widget as "com.livecode.widget.svgpath"` makes the widget kind's stand-in when libreXTalk has one (an `svgIcon` here, WID-3), as opening a stack does; otherwise a plain part that keeps the kind in its `widgetKind`. The name is optional, and `as` may come before or after `in <group>` (OXT-9).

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
