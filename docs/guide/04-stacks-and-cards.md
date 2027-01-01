# Stacks, cards, and backgrounds

A libreXTalk document is a **stack** of **cards**, like a stack of index cards. You see one card at a time. Each card holds its own buttons, fields, and pictures, and a **background** holds the parts that several cards share.

## Cards

A new stack has one card. [`create card`](../dictionary/create.command.md) adds one after the card you are on and goes to it:

```xtalk
put the number of cards
create card "Second"
put the number of cards
put the short name of this card
```

```output
1
2
Second
```

[`go`](../dictionary/go.command.md) moves between cards, by number, by name, or with `next`, `previous`, `first`, and `last`:

```xtalk
create card "Second"
go to card 1
put the number of this card
go next
put the short name of this card
```

```output
1
Second
```

A card without a name is called by its id, as in `card id 2`. Naming a card makes scripts easier to read:

```xtalk
create card
set the name of this card to "Two"
go to card "Two"
put the short name of this card
```

```output
Two
```

To come back to a card after visiting others, [`push card`](../dictionary/push.command.md) keeps it, and [`pop card`](../dictionary/pop.command.md) goes back to it. Cards pushed one after another come back in reverse order:

```xtalk
create card "Help"
go to card 1
push card
go to card "Help"
pop card
put the number of this card
```

```output
1
```

To go back through the cards you visited, use `go back`, and `go forth` to come forward again:

```xtalk
set the name of this card to "Cover"
create card "Story"
create card "End"
go card "Cover"
go card "Story"
go back
put the short name of this card
```

```output
Cover
```

## Groups

A **group** holds several controls that move together. Its size follows them: move one, and the group's rect fits them all again. To give a group a size of its own, set its [`clipsToRect`](../dictionary/clipsToRect.property.md) to true first; what reaches past it is cut off. [`controlNames`](../dictionary/controlNames.property.md) lists what it holds:

```xtalk
create button "Yes"
create button "No"
group button "Yes" and button "No"
set the name of group 1 to "Answers"
set the clipsToRect of group "Answers" to true
set the width of group "Answers" to 200
put the controlNames of group "Answers"
```

```output
Yes
No
```

## Backgrounds

To put the same button on many cards, put it in a **group** and make the group a background with [`backgroundBehavior`](../dictionary/backgroundBehavior.property.md). Each card you make after that gets the group too:

```xtalk
create button "Save"
group button "Save"
set the backgroundBehavior of group 1 to true
create card "Third"
put the short name of button 1
put the number of backgrounds
```

```output
Save
1
```

To add more to a background later, turn on [`the editBackground`](../dictionary/editBackground.property.md): new parts then go on the background instead of the card, until you turn it off.

```xtalk
create background
set the editBackground of this stack to true
create button "Next"
set the editBackground of this stack to false
put the number of buttons of background 1
```

```output
1
```

## Where a card is

Every object has an owner: a button's is its card, a card's is its stack. The **long name** spells out the whole way to it, which is useful in messages and when debugging:

```xtalk
create card "Next one"
put the long name of this card is not empty
put word 1 of the owner of this card
```

```output
true
stack
```

## Opening a card runs a handler

When you arrive at a card, it gets an [`openCard`](../dictionary/openCard.message.md) message, so a handler in the stack's script can set each card up as it opens:

```xtalk
create card "Welcome"
go to card 1
set the script of this stack to "on openCard; put the short name of this card; end openCard"
go to card "Welcome"
```

```output
Welcome
```

## Keeping your own data on a card

Any object can hold **custom properties**: give a property a new name of your own, and it is kept with the object and saved with the stack. Starting the name with `u` (for "user") keeps it clear of libreXTalk's own properties.

```xtalk
set the uScore of this card to 5
put the uScore of this card
```

```output
5
```

## Filling the screen

For a presentation, a game, or a kiosk, a stack can cover the whole screen, without a title bar. The [`fullscreenMode`](../dictionary/fullscreenMode.property.md) says how: `"letterbox"` draws the card as large as fits, in its own proportions, and empty makes the stack the size of the screen.

```xtalk norun
set the fullscreenMode of this stack to "letterbox"
set the fullscreen of this stack to true
```

Escape goes back to the window, unless a script handles `escapeKey`; so does setting [`the fullscreen`](../dictionary/fullscreen.property.md) to false.

## Printing

[`print this card`](../dictionary/print.command.md) prints the card; `print all cards` and `print marked cards` lay several out on pages. The system's print dialog opens, where you can also save a PDF.

```xtalk norun
set the printMargins to "36,36,36,36"
set the printScale to 0.5
print all cards
```

To make a PDF file without the dialog:

```xtalk norun
open printing to pdf "cards.pdf"
print all cards
close printing
```

## Closing and memory

Closing a stack hides its window, but it stays in memory, so it opens again as it was. File > Close and Remove from Memory also takes the front stack's file (its mainstack and substacks) out of memory; File > Close Stack only closes it. A stack whose [`destroyStack`](../dictionary/destroyStack.property.md) is true leaves memory by itself when it and the other stacks of its file are closed:

On a Mac, the app stops if a stack makes it use far too much memory (a quarter of the computer's, between 3 and 8 GB), so the rest of the Mac keeps running. It says so and offers to start again; changes that weren't saved are lost.

```xtalk
create stack "Scratch"
set the destroyStack of stack "Scratch" to true
put the destroyStack of stack "Scratch"
```

```output
true
```

## Saving for OpenXTalk

[`save`](../dictionary/save.command.md) picks the format from the file name: `.xtstack.html` is libreXTalk's own, and `.livecode`, `.oxtstack`, or `.rev` is OpenXTalk's, which OpenXTalk and LiveCode open. Music your scripts play with an instrument is saved as `playPMD` there, which needs the General Music library. In the IDE, File > Save Stack As... asks which.

```xtalk norun
save this stack as "My Stack.livecode"
```

What OpenXTalk can't hold, such as libreXTalk's own kinds of part, is left out, with a warning for each.

[`revert`](../dictionary/revert.command.md) goes the other way: it drops every change since the last save and shows the stack as its file has it.

## More than one stack

[`create stack`](../dictionary/create.command.md) makes a new stack; [`go`](../dictionary/go.command.md) to it or `open` it to show it in a window. A stack that belongs to another is a **substack**, saved in the same file.

```xtalk
create stack "Notes"
put the number of cards of stack "Notes"
```

```output
1
```
