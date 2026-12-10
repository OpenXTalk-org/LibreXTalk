---
name: pick
type: command
layer: host
status: built
synonyms:
rules: PCK-1, PCK-2, PCK-3
compat: MediaTalk
platforms: all
---

# pick

Shows a dialog with a list and lets the person choose lines from it. `it` gets the chosen line numbers. From Oracle Media Objects' MediaTalk.

## Syntax

```syntax
pick [multiple] <prompt> from <lines> [with <button> [or <button> [or <button>]]] [at <x>,<y>]
```

## Description

`<lines>` is the list, one choice a line, so a field or a variable holding lines works directly. With `multiple` the person can choose several lines, with Shift for a run and Command (Control on Windows and Linux) for separate lines, as in a list field; without it, one.

There are one to three buttons; the last is the default and chooses (PCK-2):

- the last button puts the chosen line numbers in `it`, separated by commas and in order, such as `2` or `1,3`; empty if none was chosen;
- with two buttons, the first puts 0;
- with three, the second puts 0 and the first -1.

With no `with`, the buttons are Cancel and OK (MediaTalk's documentation doesn't say; libreXTalk's choice, so a person can always decline). More than three buttons is an error.

`at x,y` asks the host to show the dialog there; the page and the terminal don't place it yet. On the page, double-clicking a line or pressing Return chooses with the last button, and Escape presses the first. In the terminal, the lines are numbered: typing numbers (`1,3`) chooses them, and Return alone presses the first button. With no person to ask (the default host), it presses the last button with nothing chosen (PCK-3).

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

[`answer`](answer.command.md), [`ask`](ask.command.md)
