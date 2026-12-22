---
name: xtShowInspector
type: command
layer: standard library
category: ide
status: built
synonyms: xtInspect, xtInspectorSet, xtInspectorGroup, xtInspectorRows, xtInspectorShow, xtInspectorColor, xtInspectorArray, xtInspectorApplyArray
rules: IDE-5, IDE-23, IDE-24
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

The Inspector has a row for each property: its name, and a control for its value, chosen by the property's type: a checkbox for true or false, a color swatch that asks for a color when clicked, a menu of the property's choices where it has them (as a button's `style`), and a field for anything else, set on Return or when you leave it. Read-only properties, such as the `id`, are shown dimmed and can't be changed. With several objects selected, of the same kind or not, it lists only the properties all of them have, and shows `(mixed)` where their values differ. Changing a value sets that property on every selected object. It follows the selection as it changes (`selectedObjectChanged`); with nothing selected it is empty.

`xtInspect` fills it again from the selection, and `xtInspectorSet` sets a row's property to a value on every selected object; the IDE calls both.

## Examples

```xtalk
create stack "Look"
go stack "Look"
create button "One"
choose pointer tool
select button "One"
xtShowInspector
put the label of stack "Inspector"
choose browse tool
```

```output
Inspector: button "One"
```

## Related

[`xtPropertyInfo`](xtPropertyInfo.property.md), [`selectedObject`](selectedObject.function.md)
