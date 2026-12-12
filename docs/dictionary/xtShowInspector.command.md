---
name: xtShowInspector
type: command
layer: standard library
category: ide
status: built
synonyms: xtInspect, xtInspectorCell
rules: IDE-5
compat:
platforms: all
---

# xtShowInspector

Shows the Property Inspector, a palette listing the properties of the selected objects: Tools > Inspector.

## Syntax

```syntax
xtShowInspector
```

## Description

The Inspector is a table: each row a property's name and its value. With several objects selected, of the same kind or not, it lists only the properties all of them have, and shows `(mixed)` where their values differ. Editing a value sets that property on every selected object; the `id` and other read-only properties can't be changed, and anything else edited is put back. It follows the selection as it changes (`selectedObjectChanged`); with nothing selected it is empty.

`xtInspect` fills it again from the selection, and `xtInspectorCell` takes an edited cell; the IDE calls both.

## Examples

```xtalk
create stack "Look"
go stack "Look"
create button "One"
choose pointer tool
select button "One"
xtShowInspector
put the title of stack "Inspector"
choose browse tool
```

```output
Inspector: button "One"
```

## Related

[`xtPropertyInfo`](xtPropertyInfo.property.md), [`selectedObject`](selectedObject.function.md)
