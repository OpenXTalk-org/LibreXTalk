---
name: visited
type: property
layer: object model
status: built
synonyms:
rules: BTN-19
compat: LiveCode, OpenXTalk
platforms: all
---

# visited

Whether a button has been clicked since its stack was opened. Applies to: buttons.

## Syntax

```syntax
the visited of <button>
set the visited of <button> to <true or false>
```

## Description

False at first, true from the button's first click, and then the button shows its `visitedIcon`, if it has one. It isn't saved. A script can set it either way.

## Examples

```xtalk
create button "Go"
put the visited of button "Go"
set the visited of button "Go" to true
put the visited of button "Go"
```

```output
false
true
```

## Related

[`visitedIcon`](visitedIcon.property.md)
