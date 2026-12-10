---
name: pick
type: command
layer: host
status: built
synonyms:
rules: PCK-1 to PCK-4
compat: MediaTalk
platforms: all
---

# pick

Shows a dialog with a list and lets the person choose lines from it. `it` gets the chosen line numbers. From Oracle Media Objects' MediaTalk.

## Syntax

```syntax
pick [multiple] <prompt> from <lines> [with <button> [or <button> ...]] [at <x>,<y>]
```

## Description

`<lines>` is the list, one choice a line, so a field or a variable holding lines works directly. With `multiple` the person can choose several lines, with Shift for a run and Command (Control on Windows and Linux) for separate lines, as in a [list field](listBehavior.property.md); without it, one.

There are one to six buttons; the last is the default and chooses (PCK-2, PCK-4):

- the last button puts the chosen line numbers in `it`, separated by commas and in order, such as `2` or `1,3`; empty if none was chosen;
- the button before it puts 0, the one before that -1, and so on: with three, the second puts 0 and the first -1, as in MediaTalk; with six, the first puts -4.

With no `with`, the buttons are Cancel and OK (MediaTalk's documentation doesn't say; libreXTalk's choice, so a person can always decline). MediaTalk allowed three buttons; libreXTalk allows six, and the page stacks three or more in a column with the default on top, as recent macOS alerts do. More than six is an error.

`at x,y` asks the host to show the dialog there; the page and the terminal don't place it yet. On the page, double-clicking a line or pressing Return chooses with the last button, and Escape presses the first. In the terminal, the lines are numbered: typing numbers (`1,3`) chooses them, typing another button's name presses it, and Return alone presses the first button. With no person to ask (the default host), it presses the last button with nothing chosen (PCK-3).

A script's own `pick` handler is still called when the line has no `from`.

## Examples

```xtalk
put "Ace" & return & "King" & return & "Queen" into theCards
pick "Which card?" from theCards
put "[" & it & "]"
```

```output
[]
```

## Related

[`answer`](answer.command.md), [`ask`](ask.command.md), [`listBehavior`](listBehavior.property.md)
