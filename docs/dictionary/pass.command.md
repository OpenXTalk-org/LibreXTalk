---
name: pass
type: command
layer: core syntax, object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# pass

Ends the handler and sends the same message on along the message path.

## Syntax

```syntax
pass <messageName>
```

## Examples

```xtalk
set the script of this card to "on hello; put card; end hello"
set the script of this stack to "on hello; put stack; end hello"
create button "B"
set the script of button "B" to "on hello; put button; pass hello; end hello"
send hello to button "B"
```

```output
button
card
```

## Related

[`send`](send.command.md)
