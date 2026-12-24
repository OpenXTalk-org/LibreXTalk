# Widget stand-ins (design)

Status: **agreed and built, 2026-12-05** (maintainer).
libreXTalk doesn't run LiveCode Builder.
Instead, a LiveCode widget can have a stand-in: a part definition (`part ... end part`, PRT-1) made of libreXTalk's own parts, which draws the widget and answers its properties.
The first is `svgIcon`, for the SVG Icon widget (`com.livecode.widget.svgpath`).
A widget with no stand-in stays a plain part, drawn as a gray box (OXT-7, OXT-13).

## Decisions

- **Definitions see built-in properties** (maintainer, 2026-12-05): a definition's setProp and getProp handlers fire for its instances' built-in properties too, so a stand-in follows its colors (PRT-13). An object's own script still doesn't, as in LiveCode.
- **The widget's messages, as needed** (maintainer, 2026-12-05): `OnCreate` and `OnLoad` now. `OnGeometryChanged` when a stand-in has to arrange its parts. `OnSave` when stacks are written back for LiveCode. `OnPaint` only with a canvas to paint on, which stand-ins made of parts don't need.
- **A stand-in for a single shape extends that shape's kind**, not a group around it: the instance is the widget, so `the target` of a click is the widget, as scripts from LiveCode expect.
- **What the widget saved is read in xTalk**, by the stand-in's `OnLoad`, not by the importer: a new stand-in needs no Rust.

## Rules

| Rule | What |
|---|---|
| PRT-13 | A part definition's `setProp` and `getProp` handlers also fire for the built-in properties of its instances, under the property's own name (`setProp hilite` gets `set the highlight`). `pass` goes on to the definitions it extends, and then the property is set or read; the owners' scripts never see it. |
| PRT-14 | `part <Name> kind "<identifier>"` (maintainer, 2026-12-09): the identifier a kind is registered by, in its definition's first line; it is the default of the definition's `widgetKind` property, which a `property widgetKind` line overrides. `create widget [name] as <identifier>` makes an instance; an identifier nobody registered makes a plain part keeping it (OXT-9). |
| GRC-8 | A graphic's SVG path with a `lineSize` of 0 is filled with its effective foreColor, unless the graphic sets a backColor. `maintainAspectRatio` (false at first) draws the path as large as fits in the rect, in the middle, instead of stretched. |
| GRC-9 | A graphic's `flipped` (false at first) turns its SVG path top to bottom, and then its `angle` (0 at first, kept as set) turns it clockwise by that many degrees about the path's own 0,0; the box of the turned path, its curves included, is what fills the rect. The path's text doesn't change. |
| WID-1 | `svgIcon`, a standard kind that extends graphic, stands in for the SVG Icon widget: `iconPath` is its SVGPath; setting it empties `iconPresetName`, and setting a preset name empties the path (libreXTalk has no preset icons yet); while `hilite` is true it is filled with its hiliteColor; `fillRule` takes `non-zero` and `even-odd`; `flipped` and `angle` are the graphic's (GRC-9). Scripts reach it as `widget "Name"`. |
| WID-2 | `create <kind>` sends `OnCreate` to the new instance and to the instances inside it, after `it` is set. Only the instance's definitions get it. When a handler the engine sent ends, `the result` is as it was when the message was sent. |
| WID-4 | Saved in OpenXTalk's format (OXT-20), each stand-in is the widget it stands in for (2026-12-24, maintainer: "our stand-in parts should export back to OXT widget instance data where possible"). Before the save its definition gets `OnSave`, and what the handler returns (an array, in the widget's own names) is the widget's state; one with no OnSave is saved with its kind alone, and the host gets a warning. The definition's own properties and parts go into the state, not the file; the script's custom properties stay. The save goes on once the handlers have run. The SVG icon's widget is made from its path by the writer, as a copy's is (CPY-11): a highlighted icon keeps its foreColor, since its backColor is the hiliteColor. The piano and the tree view have OnSave; the browser and the gradient ramp editor don't (what the browser widget saves isn't known; the ramp saves only its kind). |
| WID-3 | A definition whose `widgetKind` property's default is a LiveCode widget kind stands in for it. When a stack opens, each widget of that kind becomes an instance, its saved state is taken out of `widgetState`, and its definition gets `OnLoad` with it, after the stack's scripts are in place. `the result` says which stand-in draws which kind. A script's `open stack` goes on once the stand-ins' `OnLoad` handlers have run, with the stack's reference (2026-12-09); `create widget ... as <kind>` makes the stand-in too (OXT-9). |

| GRE-1 | `gradientRampEditor` (2026-12-17), a standard kind that extends part, stands in for the Gradient Ramp Editor widget (`com.livecode.widget.gradientrampeditor`): a new one is 128 by 32 with the stops red, half see-through green, and blue; one from a stack file gets those stops at its own rect (OXT saves only the kind). |
| GRE-2 | Its `gradientStops` are one stop a line, offset,red,green,blue,alpha; a stop without an alpha gets 255; empty lines are dropped; anything else is an error. Setting them sets a `selectedStop` past the last to 0. |
| GRE-3 | Its `selectedStop` is 0 (none) to the number of stops; anything else is an error. Setting either property from a script sends nothing. |
| GRE-4 | The page draws it as OXT does (a ruler 0 to 100 with a number every 5, the gradient over a checkerboard between two rulers when it is 70 or more high, each stop a pointer and a square of its color, the chosen one outlined in blue and marked at the top). The mouse, libreXTalk's own until OXT's is checked: a press on a stop chooses it, dragging moves it, dragging it more than 24 below takes it away when more than two are left, a press elsewhere adds a stop of the ramp's color there and chooses it; on release the page sets the properties and sends `gradientStopsChanged` and `selectedStopChanged` (with the number, 0 when the chosen stop was taken away), as one job for the engine, so the screen is drawn again once; while a stop moves only the editor is drawn, at most once a frame, and a gradient fill keeps its old picture until the new one is decoded (2026-12-17, the maintainer found it flickered). |

## Observed

The SVG Icon widget in OpenXTalk Beyond, with scripts, on 2026-12-05:

- A new one shows the preset `Star`, with `maintainAspectRatio` true, `flipped` false, `angle` 0, `highlight` false, and `fillRule` `non-zero`.
- Setting `iconPath` empties `iconPresetName`. A preset name it doesn't know gives an empty path, with no error.
- `fillRule` keeps whatever text it is given.
- `scaledWidth` and `scaledHeight` give the drawn size: 30 by 60 for a path 10 wide and 20 high in a rect 100 by 60, and 100 by 60 with `maintainAspectRatio` false.
- `the properties` of the widget have only the properties every object has.
- `angle` reads back as set (370, -90), and doesn't change `scaledWidth` or `scaledHeight`. Pictures of the card showed the icon turned clockwise, and the turned shape fitted to the rect: a triangle 10 wide and 20 high, turned 90 degrees, filled a rect 200 by 100. `flipped` turned it top to bottom, before the angle turned it.
- A saved stack keeps `angle`, `fillRule`, `flip vertically`, `hilited`, `iconPresetName`, `maintain aspect ratio`, and `svg path` (the path, even for a preset) in the widget's state, and `foreColor` and `hiliteColor` as properties of the widget.

The Gradient Ramp Editor widget in OpenXTalk Beyond, with scripts and snapshots, on 2026-12-17: kind `com.livecode.widget.gradientrampeditor`; a new one is 128 by 32 with stops `0,255,0,0,255`, `0.5,0,255,0,128`, `1,0,0,255,255` and selectedStop 0; stops read back with an alpha; setting either property sends no message; a selectedStop past the stops is an error; it saves nothing but its kind; its look in snapshots at 300 by 60 and 400 by 120. Scripted clicks (`click at`) don't reach it in a hidden stack, so its mouse handling wasn't observed.

## Later

- `scaledWidth` and `scaledHeight`.
- An icon set for `iconPresetName`, under a license the project allows.
- Stand-ins for other widgets.
