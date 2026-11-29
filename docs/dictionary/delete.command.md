---
name: delete
type: command
layer: core syntax, engine, object model
status: built
synonyms:
rules: ARR-3, MNU-5
compat: HyperCard, LiveCode
platforms: all
---

# delete

Deletes a chunk, an object, a variable or array element, a menu, or a menu item.

## Syntax

```syntax
delete <chunk> of <container>
delete <object>
delete variable | global | local <variable>[<key>]
delete menu <name>
delete menuItem <item> of menu <name>
```

## Description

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
