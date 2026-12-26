---
name: shiftKey
type: function
layer: engine, backend
status: built
synonyms: optionKey, altKey, commandKey, controlKey, capsLockKey, cmdKey, ctrlKey, eventShiftKey, eventOptionKey, eventAltKey, eventCommandKey, eventControlKey, eventCapsLockKey
rules: KEY-4, SYN-5, KEY-13
compat: HyperCard, LiveCode
platforms: all
---

# shiftKey

Whether a modifier key is held down: `down` or `up`.


`cmdKey` and `ctrlKey` are the short forms of `commandKey` and `controlKey`, as in OpenXTalk (SYN-5).
## Syntax

```syntax
the shiftKey
the optionKey
the altKey
the commandKey
the controlKey
the capsLockKey
the eventShiftKey
```

## Description

The backend tells the engine which keys are held as they change, so a handler can check them, for example to do something else on a shift-click. `the optionKey` and `the altKey` are the same key (Option on macOS, Alt elsewhere). As in LiveCode, `the commandKey` is the Command key on macOS and the Control key elsewhere; `the controlKey` is always Control. `the capsLockKey` is `down` while Caps Lock is on. With no backend, every key is `up`.

`the eventShiftKey` and the others with `event` before them are the keys as they were when the message came (KEY-13), as in OpenXTalk. The backend reports the keys with each message, so they answer the same.

## Examples

```xtalk
put the shiftKey && the commandKey
if the optionKey is up then put "no option"
```

```output
up up
no option
```
