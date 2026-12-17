---
name: defaultMenubar
type: property
layer: engine
status: built
synonyms:
rules: MNU-16
compat: LiveCode
platforms: all
---

# defaultMenubar

The menubar shown when the front window has none of its own: a group of menu buttons, one menu each.

## Syntax

```syntax
the defaultMenubar
set the defaultMenubar to <group>
```

## Description

The value is the group's long id, or empty for none. The group may be in a hidden stack, as LiveCode's IDE keeps its menus.

It may be set to a group's name alone, as MetaCard's IDE does (`set the defaultMenubar to "MetaCard Menu Bar"`): a group of the current stack by that name, else of another stack in memory (MNU-35).

The web page shows these menus in a bar at its top, as a desktop shows its menu bar. Choosing an item sends `menuPick` to its button, as for any menu.

## Examples

```xtalk
create group "Menus"
create button "File" in group "Menus"
set the defaultMenubar to the long id of group "Menus"
put word 1 of the defaultMenubar
```

```output
group
```

## Related

[`menubar`](menubar.property.md)
