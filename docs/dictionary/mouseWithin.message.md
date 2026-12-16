---
name: mouseWithin
type: message
layer: object model, backend
status: built
synonyms:
rules: EVT-18, EVT-12
compat: HyperCard, LiveCode
platforms: all
---

# mouseWithin

Sent again and again, about ten times a second, while the pointer is over a part, or the card.

## Syntax

```syntax
on mouseWithin
  <statements>
end mouseWithin
```

## Description

It is sent only while a handler on the message path takes it, and a new one waits until the last has finished. [`mouseMove`](mouseMove.message.md) costs less when only movement matters.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on mouseWithin; put within; end mouseWithin"
send mouseWithin to button "B"
```

```output
within
```

## Related

[`mouseEnter`](mouseEnter.message.md), [`mouseLeave`](mouseLeave.message.md)
