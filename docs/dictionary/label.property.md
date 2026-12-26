---
name: label
type: property
layer: object model
status: built
synonyms: title
rules: BTN-20
compat: HyperCard, LiveCode
platforms: all
---

# label

The text a button shows instead of its name; an option menu's choice. Applies to: buttons.

## Syntax

```syntax
the label of <object>
set the label of <object> to <value>
```

## Description

A new button without a name starts with a label that says what it is, such as `Button`, `Default`, or `Check Box`, which follows its style until the button is given a label or a name. A name takes the starting label's place, and shows.

## Examples

```xtalk
create button "B"
set the label of button "B" to "Press"
put the label of button "B"
```

```output
Press
```
