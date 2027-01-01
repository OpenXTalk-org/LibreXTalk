---
name: delete
type: command
layer: core syntax, engine, object model
status: built
synonyms:
rules: ARR-3, MNU-5, URL-9, URL-13
compat: HyperCard, LiveCode
platforms: all
---

# delete

Deletes a chunk, an object, a variable or array element, a menu, or a menu item.

## Syntax

```syntax
delete <chunk> of <container>
delete <object>
delete <variable holding an object>
delete [the selection]
delete variable | global | local <variable>[<key>]
delete menu <name>
delete menuItem <item> of menu <name>
delete file <path>
delete folder <path>
delete url <address>
```

## Description

`delete tObj` deletes the object whose reference the variable holds (OBJ-23); a variable that holds no reference is an error. `delete the selection`, or `delete` alone, removes the selected text of a field (SEL-6). `delete file` and `delete folder` (an empty one) remove them from the disk; one that can't be deleted leaves "can't delete that file" in `the result`, as OpenXTalk does, and the script goes on (URL-9, URL-10). `delete url` deletes the file of a `file:` [`url`](url.keyword.md), or asks a web site to delete what is at a web address.

Deleting a chunk removes it with one delimiter. Deleting an object removes it and everything in it; the last card, the last stack, and a background in use can't be deleted. `delete variable` removes an array element, or unsets the variable.

## Examples

```xtalk
put "a,b,c" into t
delete item 2 of t
put t
put {"x": 1, "y": 2} into a
delete variable a["x"]
put the keys of a
```

```output
a,c
y
```

## Related

[`create`](create.command.md)
