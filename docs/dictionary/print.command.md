---
name: print
type: command
layer: engine, backend
status: built
synonyms:
rules: PRN-1, PRN-2, PRN-3, PRN-4, PRN-5, PRN-6
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# print

Prints cards, laid out on pages.

## Syntax

```syntax
print this card
print <card> [from <topLeft> to <bottomRight>] [into <pageRect>]
print <stack>
print all cards
print marked cards
print <number> cards
print break
open printing [with dialog]
open printing to pdf <file> [with options <array>]
close printing
cancel printing
reset printing
```

## Description

The page opens the system's print dialog, where a person chooses the printer, or saves a PDF. Cards are printed as they are drawn, their text as text, so it is sharp at any size. They print in light mode even when the system is dark, unless the stack's [`stackAppearance`](stackAppearance.property.md) is dark.

`print <number> cards` starts with the current card. `from ... to ...` prints only that part of a card. `into` says where on the page the card goes, as left, top, right, and bottom in points (72 to an inch), and scales it to that rect.

Without `into`, cards go across the page and then down, and on to another page when there is no more room. [`printMargins`](printMargins.property.md), [`printGutters`](printGutters.property.md), [`printScale`](printScale.property.md), [`printRowsFirst`](printRowsFirst.property.md), [`printPaperSize`](printPaperSize.property.md), and [`printPaperOrientation`](printPaperOrientation.property.md) change how; `reset printing` puts them all back.

Each `print` is a job of its own. To print several as one, start with `open printing` and end with `close printing`; `print break` starts a new page. Each card is printed as it was at its `print`. After `cancel printing` nothing prints until `close printing`, and `the result` is then `Cancel`. A browser doesn't tell whether the person canceled its dialog.

`open printing to pdf` makes a PDF file instead, with no dialog, at `close printing`; `the result` is `can't open file` if it can't be written. It works in the native app too. For now each page in it is a picture, 216 dots to an inch, so its text is sharp but can't be selected or searched; for text that can, use `open printing` and choose PDF in the print dialog. The array can say what the file is: its keys are `Title`, `Author`, `Subject`, `Keywords`, `Creator`, and `Producer`. Without a `Title`, [`printTitle`](printTitle.property.md) is used. Making a file needs permission to write files, as [`put`](put.command.md) into a `file:` url does.

Not built yet, each stopping with an error where it runs: the print dialog in the native app, any printing in a terminal, `answer printer`, `answer page setup`, and printing one control by itself.

## Examples

```xtalk norun
open printing
repeat with x = 1 to the number of cards
  print card x
end repeat
close printing
```

```xtalk norun
put "My Cards" into tInfo["Title"]
open printing to pdf "cards.pdf" with options tInfo
print all cards
close printing
```

```xtalk norun
print this card into 72,72,540,400
```

## Related

[`mark`](mark.command.md), [`printTitle`](printTitle.property.md), [`printCardBorders`](printCardBorders.property.md)
