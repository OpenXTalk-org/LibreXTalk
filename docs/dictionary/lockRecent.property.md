---
name: lockRecent
type: property
layer: engine
status: built
synonyms:
rules: LCK-4, LCK-6
compat: LiveCode
platforms: all
---

# lockRecent

Whether cards shown now are kept out of the list of cards visited. The same as `lock recent` and `unlock recent`.

## Syntax

```syntax
the lockRecent
set the lockRecent to true | false
```

## Description

While it is true, `go back`, `go forth`, [`recent card`](recent.keyword.md), and [`the recentCards`](recentCards.property.md) pass over the cards a script goes to (LCK-6), so a script can visit cards that the person shouldn't go back to. The place in the list stays where it was: `go back` from such a card goes to the one before the last card listed, as in OpenXTalk.

It is false again when the last handler ends (LCK-4), and when a stack opens as a palette, a modeless dialog, or a modal dialog.

## Examples

```xtalk
set the name of this card to "One"
create card "Two"
lock recent
create card "Secret"
unlock recent
put line 1 of the recentNames
go back
put the short name of this card
```

```output
Two
One
```

## Related

[`go`](go.command.md), [`recentCards`](recentCards.property.md), [`lock messages`](lock-messages.command.md)
