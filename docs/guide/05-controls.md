# Buttons, fields, and other controls

The things on a card are **controls**: buttons to click, fields that hold text, scrollbars, graphics, images, players, and more. In the IDE you draw them with the Tools palette (tap Command, Control, or Option to go back to the Pointer tool); a script can make them too, with [`create`](../dictionary/create.command.md), and change any of their **properties** with `set`.

## Where a control is

Every control has a rectangle, [`the rect`](../dictionary/rect.property.md): its left, top, right, and bottom, in pixels from the card's top left corner. Its [`width`](../dictionary/width.property.md), [`height`](../dictionary/height.property.md), and [`loc`](../dictionary/loc.property.md) (its center) are worked out from it, and setting any of them moves or resizes the control.

```xtalk
create button "Go"
set the rect of button "Go" to 20,20,120,50
put the width of button "Go"
put the loc of button "Go"
```

```output
100
70,35
```

## Buttons

A button's name is how scripts find it; its [`label`](../dictionary/label.property.md) is what it shows, if that should be different. When it is clicked it gets a [`mouseUp`](../dictionary/mouseUp.message.md) message, which its script handles (see [Messages and time](01-messages-and-time.md)).

```xtalk
create button "Go"
set the label of button "Go" to "Go on"
put the label of button "Go"
```

```output
Go on
```

Its [`style`](../dictionary/style.property.md) makes it a checkbox, a radio button, or a menu, among others. A checkbox's [`hilite`](../dictionary/hilite.property.md) says whether it is checked:

```xtalk
create button "Sound on"
set the style of button "Sound on" to "checkbox"
set the hilite of button "Sound on" to true
put the hilite of button "Sound on"
```

```output
true
```

A menu button's text is its items, one a line, and its [`menuMode`](../dictionary/menuMode.property.md) says how it pops up:

```xtalk
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large"
put line 2 of the text of button "Size"
```

```output
Large
```

## Fields

A field holds text. You can `put` into it, read it, and use every chunk from [Text and chunks](03-text-and-chunks.md) on it:

```xtalk
create field "Notes"
put "Hello" into field "Notes"
put " there" after field "Notes"
put word 2 of field "Notes"
```

```output
there
```

Text in a field can be styled, a chunk at a time, with [`textStyle`](../dictionary/textStyle.property.md), `textFont`, `textSize`, and `textColor`:

```xtalk
create field "Notes"
put "Hello there" into field "Notes"
set the textStyle of word 1 of field "Notes" to "bold"
put the textStyle of word 1 of field "Notes"
```

```output
bold
```

Whole lines have settings too: [`firstIndent`](../dictionary/firstIndent.property.md), `leftIndent`, `rightIndent`, `spaceAbove`, and `spaceBelow`, in pixels. A negative firstIndent hangs the first row out to the left of the rows it wraps to:

```xtalk
create field "Steps"
put "Steps" & return & "1. Mix the flour and the water." & return & "2. Bake." into field "Steps"
set the leftIndent of line 2 to 3 of field "Steps" to 20
set the firstIndent of line 2 to 3 of field "Steps" to -12
set the spaceBelow of line 1 of field "Steps" to 8
put the leftIndent of line 3 of field "Steps" && the spaceBelow of line 1 of field "Steps"
```

```output
20 8
```

For bullets and numbers, set the [`listStyle`](../dictionary/listStyle.property.md) of lines; a deeper [`listDepth`](../dictionary/listDepth.property.md) makes a list inside a list. The page draws the markers and counts them, and they are no part of the text:

```xtalk
create field "Steps"
put "Mix" & return & "slowly" & return & "Bake" into field "Steps"
set the listStyle of line 1 to 3 of field "Steps" to "decimal"
set the listStyle of line 2 of field "Steps" to "disc"
set the listDepth of line 2 of field "Steps" to 2
put line 3 of field "Steps"
```

```output
Bake
```

A line can also have its own [`textAlign`](../dictionary/textAlign.property.md), background color, border, and [`padding`](../dictionary/padding.property.md), or be [`hidden`](../dictionary/hidden.property.md). This makes a heading and a note in a box:

```xtalk
create field "Page"
put "Bread" & return & "Let it rest first." into field "Page"
set the textAlign of line 1 of field "Page" to "center"
set the backgroundColor of line 2 of field "Page" to "lightyellow"
set the borderWidth of line 2 of field "Page" to 1
set the padding of line 2 of field "Page" to 6
put the textAlign of line 1 of field "Page"
```

```output
center
```

A font can be named for its use instead: `(Text)` for fields, `(Message)` for buttons and labels, `(Menu)`, `(System)`, and the others [`fontNames`](../dictionary/fontNames.function.md) lists. Each is the system's own font, so a stack looks at home wherever it opens, unless [`the pseudoFonts`](../dictionary/pseudoFonts.property.md) chooses others, tried in order:

```xtalk
set the pseudoFonts["Text"] to "Georgia, Times New Roman"
create field "Story"
set the textFont of field "Story" to "(Text)"
put the textFont of field "Story"
```

```output
(Text)
```

A font that isn't installed can come from a file: [`start using font file`](../dictionary/start-using-font-file.command.md) loads it for your program only, and then any `textFont` can name it. That is how to show a language whose letters no installed font has:

```xtalk
start using font file "nowhere.ttf"
if the result is not empty then put "Choose another font file"
```

```output
Choose another font file
```

To send a stack to someone who doesn't have the font, keep the font in it with [`embed font file`](../dictionary/embed-font-file.command.md), if the font's license allows that.

A field the user shouldn't type into has its [`lockText`](../dictionary/lockText.property.md) set to true. The Tools palette's **Label Field** comes that way; clear `lockText` in the Inspector to unlock it. With [`listBehavior`](../dictionary/listBehavior.property.md) set to true, a field is locked and becomes a list: clicking a line chooses it, and `the hilitedLine` says which line is chosen.

```xtalk
create field "Colors"
set the listBehavior of field "Colors" to true
put "red" & return & "green" into field "Colors"
set the hilitedLine of field "Colors" to 2
put the hilitedLine of field "Colors"
```

```output
2
```

### A search field

A [`searchField`](../dictionary/searchField.object.md) has a magnifier, the text typed, and a button that clears it. Put what it can find in its `text`, one item a line; typing lists the matches, and choosing one sends `menuPick`.

```xtalk
create searchField "Find"
set the text of searchField "Find" to "Apple" & return & "Banana" & return & "Cherry"
set the script of searchField "Find" to "on menuPick pItem; put pItem; end menuPick"
send "menuPick Banana" to searchField "Find"
```

```output
Banana
```

For another icon, set its `iconPath` to any SVG path.

## Lists of records: data grids

A [`dataGrid`](../dictionary/dataGrid.object.md) shows a list of records: as a table with columns, or as a form with a row you design. Stacks from OpenXTalk and LiveCode open with theirs working. The Tools palette's **Data Grid** puts a table on the card, with three columns to replace with yours. To fill a table from a script, give it its text, with a tab between columns; `true` says the first line names them:

```xtalk
create dataGrid "Prices"
set the dgProp["style"] of dataGrid "Prices" to "table"
set the dgText[true] of dataGrid "Prices" to "Fruit" & tab & "Price" & return & "Cherry" & tab & "3.00" & return & "Apple" & tab & "0.40"
set the dgColumnSortType["Price"] of dataGrid "Prices" to "numeric"
set the dgProp["sort by column"] of dataGrid "Prices" to "Price"
put the dgDataOfLine[1] of dataGrid "Prices" into tRecord
put tRecord["Fruit"] && "is the cheapest, at" && tRecord["Price"]
```

```output
Apple is the cheapest, at 0.40
```

A click on a column's name sorts by it, and a double-click on a cell edits it. Thousands of records open as fast as a few, since only the rows in view are made. The Tour's Data grids card shows a table and a form side by side.

To let people put the rows in their own order, give each a handle to drag it by with `set the dgEditMode of dataGrid "Prices" to true`, and take the handles away with `false`. A form's rows then also get a red control at their left, which brings up a Delete button. To have a form's rows swiped sideways for it instead, as on a phone, `set the dgProp["enable swipe"] of dataGrid "Prices" to true`. A script can move a row too:

```xtalk
create dataGrid "Steps"
set the dgProp["style"] of dataGrid "Steps" to "table"
set the dgText[true] of dataGrid "Steps" to "Step" & return & "Bake" & return & "Mix"
dispatch "SetLineOfIndex" to dataGrid "Steps" with 2, 1
dispatch "RefreshList" to dataGrid "Steps"
put the dgText of dataGrid "Steps"
```

```output
Mix
Bake
```

To set a grid up without a script, select it with the Pointer tool and open Tools > Inspector. Its settings come after its name and place: its colors, scrollbars, and header, and for a table its columns, one a line. Choose a column in the row **column** to set its width, alignment, and sorting in the rows below. The **…** button beside **records** opens them as text, with the columns' names in the first line.

For a form, with a row you design, choose **Grid Form** in the Tools palette. Right-click it and choose **Edit Row Template**: a window opens with the group each row is a copy of. Add and arrange its parts there, and change the script of its **Row Behavior** button, which puts each record into them. Then right-click the form again and choose **Refresh Rows**.

## Scrollbars and graphics

A scrollbar's [`thumbPosition`](../dictionary/thumbPosition.property.md) is its value, between its `startValue` and [`endValue`](../dictionary/endValue.property.md); dragging it sends `scrollbarDrag`.

```xtalk
create scrollbar "Level"
set the endValue of scrollbar "Level" to 10
set the thumbPosition of scrollbar "Level" to 4
put the thumbPosition of scrollbar "Level"
```

```output
4
```

For a scrollbar that scrolls something, set its [`thumbSize`](../dictionary/thumbSize.property.md) to how much can be seen; its [`lineIncrement` and `pageIncrement`](../dictionary/lineIncrement.property.md) say how far the arrow keys and a click beside the thumb go. For a slider, set its style to `scale`, and [`showValue`](../dictionary/showValue.property.md) to true to see its number.

```xtalk
create scrollbar "Level"
set the endValue of scrollbar "Level" to 10
set the thumbSize of scrollbar "Level" to 5
set the thumbPosition of scrollbar "Level" to 10
put the thumbPosition of scrollbar "Level"
```

```output
5
```

A graphic is a shape: a rectangle, an oval, a line, a polygon, or a curve. Its colors are its `foreColor` (the line) and [`backColor`](../dictionary/backColor.property.md) (the fill).

```xtalk
create graphic "Box"
set the style of graphic "Box" to "rectangle"
set the backColor of graphic "Box" to "red"
put the backColor of graphic "Box"
```

```output
red
```

## In front and behind

[`relayer`](../dictionary/relayer.command.md) puts a control behind or in front of another, and into or out of a group:

```xtalk
create button "Go"
create button "Stop"
relayer button "Stop" before button "Go"
put the short name of button 1
```

```output
Stop
```

## Working inside a group

Right-click a group with the Pointer tool and choose Edit Group. Only what is in the group shows, each part can be moved by itself, and new controls go in the group. Parts of a scrolling group that were out of sight are all there, and a dashed outline shows the group's edges. Choose Stop Editing Group when you are done. In a script, use [`start editing`](../dictionary/start-editing.command.md) and `stop editing`.

## Showing, hiding, and deleting

[`hide`](../dictionary/hide.command.md) and [`show`](../dictionary/show.command.md) set a control's [`visible`](../dictionary/visible.property.md); [`delete`](../dictionary/delete.command.md) takes it away for good.

```xtalk
create button "Secret"
hide button "Secret"
put the visible of button "Secret"
create button "Gone"
delete button "Gone"
put the number of buttons
```

```output
false
1
```

To slide or wipe just one part of a card, as when turning the page of a calendar, lock the screen for an effect in its rect, make the change, and unlock with the effect:

```xtalk
create field "Month"
put "January" into field "Month"
lock screen for visual effect in rect the rect of field "Month"
put "February" into field "Month"
unlock screen with visual effect "push left" fast
```

## Pictures and sounds: kept in the stack, or linked

An image, an audioClip, or a videoClip is either embedded, its file kept in the stack, or linked to a file or a web address by its [`filename`](../dictionary/filename.property.md). An embedded one goes wherever the stack goes; a linked one keeps the stack small, but needs its file. Setting the `filename` removes what was embedded.

```xtalk
create audioClip "Tune"
set the text of audioClip "Tune" to "the bytes of a sound file"
set the filename of audioClip "Tune" to "music/tune.mp3"
put the text of audioClip "Tune" is empty
```

```output
true
```

[`import`](../dictionary/import.command.md) makes an embedded one from a file. [`embed`](../dictionary/embed.command.md) and [`reference`](../dictionary/reference.command.md) change one you have; both check the file first, so a wrong name loses nothing:

```xtalk norun
embed image "Logo"
reference image "Logo" from file "logo.png"
```

In the Environment Viewer (Tools menu), a stack's sounds and movies are under `media`; click one, then Inspect, to see and change its settings.

## Colors from the Color Swatches

Drag a color from **Tools > Color Swatches** onto a control to fill it, or onto an empty place to color the card. With Shift held, it sets the text color instead. The first swatch, white with a red slash, takes the color away, so the object has its owner's again. A gradient dropped on a card goes into a graphic behind everything else, named "Card gradient"; drop a plain color to take it away again.

The Gradients tab works the same way. Its second and third swatches fade the Tools palette's fill color to nothing, across and down: click a color with nothing selected to change it. A checkerboard shows where a gradient is clear.

## Icons from the icon sets

**Tools > SVG Icon Browser** lists the icons libreXTalk has. Type part of a name to find one, then drag its picture into your stack: the icon stays where you drop it, selected, with the pointer tool chosen so you can move or resize it. The menu under the search field switches sets, loads the larger ones, and opens a file of your own icons.

An icon goes only into a stack you can edit. Palettes, the ones that come with libreXTalk too, take none until you make them ordinary windows with `topLevel stack "Name"`.

## The Image Library

**Tools > Image Library** shows sets of pictures: the ones that come with libreXTalk, those in your open stacks, and libraries of your own. Double-click a picture to place it in the middle of the front stack, drag it to where you want it, or drag it onto a button to make it the button's icon; the button's stack then keeps a copy in a substack named "Resources". The **Library** menu makes a library, adds picture files or the images you selected, removes one, and saves it. A library saved as `.oxtstack` works in OpenXTalk too.

Any image can be the cursor too: `set the cursor to the id of image "Pin"`. Right-click the image with the pointer tool and choose **Set Hot Spot** to click where it points. The cursor lasts until the script ends, unless `lock cursor` comes first. The Tour's Cursors card shows it.

Line art in pure black and white that you import, and the HyperCard icons, are drawn in the object's own colors, so they stay readable in a dark window. Color a button's icon by coloring the button:

```xtalk
create button "Home"
set the colors of button "Home" to "white" & return & "navy"
```

For a picture that must stay black on white, such as a scanned page, set its [`followColors`](../dictionary/followColors.property.md) to false.

## Characters you can't type

**Tools > Unicode Glyph Browser** shows every character of Unicode, a block at a time, in the font you choose. Click a place in one of your fields, then click a character: it is typed there, and copied too, so you can paste it elsewhere.

## Seeing and changing any setting

Tools > Inspector shows the properties of what is selected, each with a control that suits it. A `…` button opens a window for text of several lines, or chooses a file; shadows, gradients, and custom properties open in the Array Editor. Right-click while editing for the Card Inspector and Stack Inspector.

## Sharing one script

When many controls should act alike, such as every square of a game board, give them one script with [`the behavior`](../dictionary/behavior.property.md): a button holds the script, and each control sets its behavior to that button's long id. In the behavior's handlers, `me` is the control that was clicked.

## A title beside a menu

An option menu shows its choice, not what the choice is for. Its [`titleWidth`](../dictionary/titleWidth.property.md) makes room at its left for its name:

```xtalk
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large"
set the width of button "Size" to 200
set the titleWidth of button "Size" to 60
```

## Keys with Command, Control, or Option

A card or field gets [`commandKeyDown`](../dictionary/commandKeyDown.message.md) when a key is typed with Command held (Control on Windows and Linux), unless a menu has that shortcut:

```xtalk
on commandKeyDown pKey
  if pKey is "j" then go next card
  else pass commandKeyDown
end commandKeyDown
```

On Windows and Linux, a button can also have an underlined letter that clicks it with Alt. Its [`mnemonic`](../dictionary/mnemonic.property.md) says which letter of its label:

```xtalk
create button "Save"
set the mnemonic of button "Save" to 1
```
