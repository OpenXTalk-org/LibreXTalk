---
name: accelKey
type: property
layer: object model, backend
status: built
synonyms: accelMods, accelText, acceleratorKey, acceleratorText, acceleratorModifiers
rules: BTN-12, SYN-4
compat: LiveCode, OpenXTalk
platforms: all
---

# accelKey

A key that clicks a button; `accelMods` are the modifier keys it needs, and `accelText` is text to show for it. Applies to: buttons.


The long names `acceleratorKey`, `acceleratorText`, and `acceleratorModifiers` are the same properties (SYN-4).
## Syntax

```syntax
set the accelKey of <object> to <value>
get the accelKey of <object>
```

## Description

Pressing the key with exactly the modifiers in `accelMods` (by commas: `command`, `control`, `option` or `alt`, `shift`; Command is Control off a Mac, as for menu shortcuts) clicks the button in the front window, before any menu's shortcut. Without modifiers it isn't taken while you type in a field. `accelText` is only kept, for a script to show. Keys that aren't characters go by name: `return`, `enter` (the keypad's), `tab`, `space`, `escape`, `delete`, `backspace`, `home`, `end`, `pgup`, `pgdown`, `left`, `right`, `up`, `down`, and `f1` on.

## Examples

```xtalk
create stack "Try accelKey"
go stack "Try accelKey"
create button "One"
set the accelKey of button "One" to "k"
set the accelMods of button "One" to "command"
put the accelKey of button "One" && the accelMods of button "One"
```

```output
k command
```

## Related

[`menuMode`](menuMode.property.md)
