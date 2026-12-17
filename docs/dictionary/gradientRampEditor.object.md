---
name: gradientRampEditor
type: object
layer: standard library, backend
status: partial
synonyms: gradientStops, selectedStop
rules: GRE-1, GRE-2, GRE-3, GRE-4
compat: OpenXTalk (the Gradient Ramp Editor widget, com.livecode.widget.gradientrampeditor)
platforms: all
---

# gradientRampEditor

A ruler with a gradient and its stops, which the person edits with the mouse: libreXTalk's stand-in for OpenXTalk's Gradient Ramp Editor widget. A standard kind defined in the standard library with `part gradientRampEditor extends part`.

## Syntax

```syntax
create widget [<name>] as "com.livecode.widget.gradientrampeditor"
the gradientStops of <gradientRampEditor>
set the gradientStops of <gradientRampEditor> to <stops>
the selectedStop of <gradientRampEditor>
set the selectedStop of <gradientRampEditor> to <number>
```

## Description

It has the widget's properties, as OpenXTalk-Beyond keeps them (observed 2026-12-17):

- `gradientStops`: the stops, one a line: offset (0 to 1), red, green, blue, alpha. A stop without an alpha gets 255 (GRE-2). A new one is 128 by 32 with red, half see-through green, and blue.
- `selectedStop`: the stop chosen, counted from 1, or 0 for none; another number is an error (GRE-3).

Setting them from a script sends nothing. The web page draws it as OpenXTalk does: a ruler from 0 to 100, the gradient over a checkerboard when it is tall enough, and each stop as a pointer and a square of its color, the chosen one outlined in blue (GRE-4). With the mouse, libreXTalk's own way until OpenXTalk's is checked: a press on a stop chooses it, dragging moves it, dragging it well below takes it away if more than two are left, and a press anywhere else adds a stop of the ramp's color there. Each change sets the properties, then sends [`gradientStopsChanged`](gradientStopsChanged.message.md) or [`selectedStopChanged`](selectedStopChanged.message.md).

The gradientStops are written as a [`fillGradient`](fillGradient.property.md)'s ramp is, so a handler can pass them straight on. OpenXTalk doesn't save the stops in a stack file: one from OpenXTalk opens with the first stops.

## Examples

```xtalk
create widget "Ramp" as "com.livecode.widget.gradientrampeditor"
set the gradientStops of widget "Ramp" to "0,255,0,0" & return & "1,0,0,255"
put the gradientStops of widget "Ramp"
put the selectedStop of widget "Ramp"
```

```output
0,255,0,0,255
1,0,0,255,255
0
```

## Related

[`fillGradient`](fillGradient.property.md), [`gradientStopsChanged`](gradientStopsChanged.message.md), [`selectedStopChanged`](selectedStopChanged.message.md)
