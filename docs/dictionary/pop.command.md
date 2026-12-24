---
name: pop
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtPopCard, xtPopCardGo
rules: PSH-2, PSH-3
compat: HyperCard, LiveCode
platforms: all
---

# pop

Takes the card pushed last off the list, and goes to it, or puts its long id in a container.

## Syntax

```syntax
pop card
pop card into <container>
pop card before <container>
pop card after <container>
```

## Description

`pop card` goes to the card that `push` kept last, and takes it off the list. With `into`, `before`, or `after`, the card's long id goes into the container instead, and the card shown doesn't change (PSH-2).

When nothing was pushed, OpenXTalk goes to the Home card; libreXTalk has no Home card, so it gives OpenXTalk's error for that case, "pop: nothing pushed and no Home card to go to" (PSH-3).

The parser reads `pop card`, and the standard library's `xtPopCard` and `xtPopCardGo` do the work, in xTalk. `pop` is a command only when `card` follows, so a handler named `pop` still works. From HyperCard 1.0, as OpenXTalk has it.

## Examples

```xtalk
create card
push card 2
pop card into tCard
put tCard is the long id of card 2
put the number of this card
```

```output
true
2
```

## See also

- [push](push.command.md)
- [go](go.command.md)
