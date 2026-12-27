---
name: linkColor
type: property
layer: engine, backend
status: built
synonyms: linkHiliteColor, linkVisitedColor, underlineLinks
rules: STY-10
compat: LiveCode, OpenXTalk
platforms: web
---

# linkColor

The color of link text in fields: text whose `textStyle` includes `link`, or that has a `linkText`. Applies to: stacks, and as a global setting.

## Syntax

```syntax
set the linkColor [of <stack>] to <color>
set the linkHiliteColor [of <stack>] to <color>
set the linkVisitedColor [of <stack>] to <color>
set the underlineLinks [of <stack>] to {true | false}
```

## Description

`linkColor` is a link's color; `linkHiliteColor` its color while it is pressed; `linkVisitedColor` its color once clicked; `underlineLinks` whether links are underlined. Each is a global setting, and a stack can set its own, which comes first; a stack's is empty until set. A link with a text color of its own keeps it.

The global colors at first are OpenXTalk's: 0,0,238 (blue), 255,0,0 (red) while pressed, and 81,24,128 (dark purple) once visited. Those are for a light card: in a stack drawn dark (see `stackAppearance`), a link color that neither the stack nor a script has set is drawn lighter, so it can be read. Visited links are remembered while the page is open.

## Examples

```xtalk
set the linkColor of this stack to "0,128,0"
set the underlineLinks of this stack to false
put the linkColor of this stack && the underlineLinks of this stack
```

```output
0,128,0 false
```

## Related

[`linkClicked`](linkClicked.message.md), [`linkText`](linkText.property.md), [`textStyle`](textStyle.property.md)
