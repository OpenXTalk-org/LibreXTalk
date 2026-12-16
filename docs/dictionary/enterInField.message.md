---
name: enterInField
type: message
layer: backend
status: built
synonyms:
rules: KEY-8
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# enterInField

Sent to a field when the keypad's Enter key is pressed while typing in it; Return sends `returnInField`.

## Syntax

```syntax
on enterInField
  <statements>
end enterInField
```

## Description

Passed, a new line is typed, as for Return. Like the other key messages added with it, it is sent only when a handler on the message path would receive it (EVT-12), so a stack without one keeps the browser's own behavior for the key.

## Examples

```xtalk
create field "F"
set the script of field "F" to "on enterInField; put 13; end enterInField"
send "enterInField" to field "F"
```

```output
13
```

## Related

[`enterKey`](enterKey.message.md), [`returnInField`](returnInField.message.md)
