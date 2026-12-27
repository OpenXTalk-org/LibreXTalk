---
name: xtShowInspector
type: command
layer: standard library
category: ide
status: built
synonyms: xtInspectObject, xtInspectCard, xtInspectStack, xtInspectorMore, xtInspectorApplyText, xtInspectorReplace, xtInspectorAddKey, xtInspectorPutKey, xtInspectorRemoveKey, xtInspect, xtInspectorSet, xtInspectorGroup, xtInspectorRows, xtInspectorShow, xtInspectorColor, xtInspectorArray, xtInspectorApplyArray
rules: IDE-5, IDE-23, IDE-24, IDE-25
compat:
platforms: all
---

# xtShowInspector

Shows the Property Inspector, a palette listing the properties of the selected objects: Tools > Inspector.

## Syntax

```syntax
xtShowInspector
xtInspectObject <object>
```

## Description

The Inspector has a row for each property: its name, and a control for its value, chosen by the property's type: a checkbox for true or false, a color swatch that asks for a color when clicked, a menu of the property's choices where it has them (as a button's `style`), and a field for anything else, set on Return or when you leave it. Read-only properties, such as the `id`, are shown dimmed and can't be changed. With several objects selected, of the same kind or not, it lists only the properties all of them have, and shows `(mixed)` where their values differ. Changing a value sets that property on every selected object. It follows the selection as it changes (`selectedObjectChanged`); with nothing selected it shows the object last given to it, if any.

`xtInspectObject` shows any object, also one that can't be selected: a stack, a card, an audioClip, or a videoClip. It stays until something is selected. The Environment Viewer uses it, and the objects' menu has Card Inspector and Stack Inspector.

Beside text that may have several lines, and beside a `filename`, is a `…` button: it opens a window with all the lines, or asks for a file. A value of several lines is changed only in that window. An array, such as `dropShadow`, `backGradient`, or `customProperties`, opens in the Array Editor, where keys are added, changed, and removed. What an image or a clip has embedded shows its size, and a click replaces it from a file; linking to a file instead asks first, as that removes what is embedded.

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
