---
name: push
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtPushCard
rules: PSH-1
compat: HyperCard, LiveCode
platforms: all
---

# push

Keeps a card on a list, so that `pop card` can go back to it later.

## Syntax

```syntax
push card
push this card
push recent card
push <card>
```

## Description

`push card` and `push this card` keep the card the stack shows; `push recent card` the one shown before it (see [`recent`](recent.keyword.md)); `push card "Start"` or `push first card` keeps another. The card's long id goes on the top of the list, and `pop` takes the cards back off in the reverse order (PSH-1). The list lasts until the engine stops, and is shared by every stack.

The parser reads `push`, and the standard library's `xtPushCard` keeps the list, in xTalk. `push` is a command only when a card follows, so a handler named `push` still works. From HyperCard 1.0, as OpenXTalk has it.

## Examples

```xtalk
create card
push card 1
go to card 2
pop card
put the number of this card
```

```output
1
```

## See also

- [pop](pop.command.md)
- [go](go.command.md)
