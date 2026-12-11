---
name: exists
type: function
layer: object model
status: built
synonyms: existence
rules: OBJ-42, OBJ-45
compat: HyperCard, LiveCode
platforms: all
---

# exists

Whether an object is there: `true` or `false`.

## Syntax

```syntax
exists(<object>)
existence(<object>)
```

## Description

The same as [`there is a`](there-is.operator.md), as a function. The object can be written out (`exists(button "OK" of card "Prefs")`), or be a value holding its reference, such as a long id kept in a variable: once that object is deleted, it gives `false`. To find out whether any object of a kind is on the current card, ask for the first: `exists(image 1)`.

Anything else gives `false`, never an error: other text, and a chunk of a variable or of text, even one that is there (`exists(line 1 of tText)`), as OpenXTalk 9.7.1 gives them (checked 2026-12-11). A chunk of a field is whether the field exists, even an empty one (OBJ-45). For files and folders, use `there is a file`.

## Examples

```xtalk
create button "OK"
put the long id of button "OK" into tButton
put exists(button "OK") && exists(field "Notes")
delete button "OK"
put exists(tButton)
```

```output
true false
false
```

## Related

[`there is a`](there-is.operator.md)
