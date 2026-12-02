---
name: linkClicked
type: message
layer: object model, backend
status: built
synonyms:
rules: STY-8
compat: LiveCode
platforms: all
---

# linkClicked

Sent to a locked field when the person clicks text whose `textStyle` includes `link`, or that has a `linkText`. The parameter is the clicked text's `linkText`, or the text itself when it has none.

## Syntax

```syntax
on linkClicked pLink
  <statements>
end linkClicked
```

## Description

The web page sends it as the person uses the stack (CLAUDE.md 5.18), on the button's release over the same link it was pressed on. The field must be locked (`lockText`), as in LiveCode; in an unlocked field a click places the text cursor. A script can send it too, with `send`.

## Examples

```xtalk
create field "Help"
set the script of field "Help" to "on linkClicked pLink; put pLink; end linkClicked"
send "linkClicked docs.html" to field "Help"
```

```output
docs.html
```

## Related

[`linkText`](linkText.property.md), [`textStyle`](textStyle.property.md), [`htmlText`](htmlText.property.md)
