---
name: customPropertySet
type: property
layer: object model
status: built
synonyms: customPropertySets
rules: PRP-16
compat: LiveCode, OpenXTalk
platforms: all
---

# customPropertySet

The set of custom properties a script is using, of the named sets an object can have. The `customPropertySets` lists their names, one a line. Applies to: every object.

## Syntax

```syntax
the customPropertySet of <object>
set the customPropertySet of <object> to <name>
the customPropertySets of <object>
set the customPropertySets of <object> to <lines>
the <set>["<property>"] of <object>
set the <set>["<property>"] of <object> to <value>
the customKeys["<set>"] of <object>
the customProperties["<set>"] of <object>
```

## Description

Sets keep groups of custom properties apart, so two scripts can each have a `uName` on the same object. `the uSet["uName"] of button 1` reads a property in a set at any time, and setting one makes the set if it is new.

Choosing a set with the customPropertySet makes its properties the object's custom properties: `the uName of button 1`, the [`customKeys`](customKeys.property.md), and the [`customProperties`](customProperties.property.md) are then those of the set. Set it to empty to go back to the properties that are in no set. The choice isn't saved with the stack; the sets are.

Setting the customPropertySets keeps the sets listed, makes the new ones, empty, and deletes the others with what is in them.

An array put whole in a property (`set the uList of button 1 to tArray`) is one custom property, not a set. Setting such a property that is a set replaces what is in the set.

## Examples

```xtalk
create button "B"
set the uName of button 1 to "Ann"
set the uGame["uName"] of button 1 to "Player 1"
put the uName of button 1
set the customPropertySet of button 1 to "uGame"
put the uName of button 1
set the customPropertySet of button 1 to empty
put the customPropertySets of button 1
```

```output
Ann
Player 1
ugame
```

## Related

[`customKeys`](customKeys.property.md), [`customProperties`](customProperties.property.md)
