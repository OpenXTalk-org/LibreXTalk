---
name: dynamicPaths
type: property
layer: object model
status: built
synonyms:
rules: DYN-1
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# dynamicPaths

Whether a handler that goes to another card can call that card's handlers. Applies to: stacks.

## Syntax

```syntax
the dynamicPaths of <stack>
set the dynamicPaths of <stack> to {true | false}
```

## Description

Normally a handler calls handlers on its own message path, whatever card it goes to. When this is true, as HyperCard did it, the card shown now, its backgrounds, and its stack are looked at too, after the handler's own path.

It is false for new stacks, and true for stacks imported from HyperCard.

## Examples

```xtalk
set the script of this card to "on hello; put 5; end hello"
create card
create button "B"
set the script of button "B" to "on mouseUp; go card 1; hello; end mouseUp"
set the dynamicPaths of this stack to true
send "mouseUp" to button "B"
```

```output
5
```

## Related

[`HCAddressing`](HCAddressing.property.md)
