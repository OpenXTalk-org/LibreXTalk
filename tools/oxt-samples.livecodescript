script "OXT Samples"
-- Makes small sample stacks in OpenXTalk (or LiveCode), each differing
-- from a plain one by a single property, so libreXTalk can learn from the
-- bytes which flag bit or field each property sets (CLEANROOM rule 1:
-- observed behavior of running software; docs/design/oxt-import.md).
--
-- How to use: open this file in OpenXTalk Beyond (File > Open Stack),
-- then type makeSamples in the message box and press Return. Choose an
-- empty folder; about 40 small stacks are saved there.

command makeSamples
   answer folder "Choose an empty folder for the sample stacks:"
   if it is empty then exit makeSamples
   put it into tFolder

   -- The reference: a stack with one card and nothing on it.
   sample tFolder, "stack-plain", "", ""
   sample tFolder, "stack-title", "", "set the title of this stack to " & quote & "Title" & quote
   sample tFolder, "stack-custom", "", "set the cTest of this stack to 42"

   -- Buttons
   sample tFolder, "button-plain", "button", ""
   sample tFolder, "button-label", "button", "set the label of tObj to " & quote & "Hi" & quote
   sample tFolder, "button-icon", "button", "set the icon of tObj to 200"
   sample tFolder, "button-labelwidth", "button", "set the labelWidth of tObj to 50"
   sample tFolder, "button-margins0", "button", "set the margins of tObj to 0"
   sample tFolder, "button-margins9", "button", "set the margins of tObj to 9"
   sample tFolder, "button-menu", "button", "set the style of tObj to " & quote & "menu" & quote & "; set the text of tObj to " & quote & "One" & quote & " & cr & " & quote & "Two" & quote
   sample tFolder, "button-menulines", "button", "set the style of tObj to " & quote & "menu" & quote & "; set the menuLines of tObj to 5"
   sample tFolder, "button-hilite", "button", "set the style of tObj to " & quote & "checkbox" & quote & "; set the hilite of tObj to true"
   sample tFolder, "button-noshowname", "button", "set the showName of tObj to false"
   sample tFolder, "button-hidden", "button", "hide tObj"
   sample tFolder, "button-disabled", "button", "disable tObj"
   sample tFolder, "button-script", "button", "set the script of tObj to " & quote & "on mouseUp" & quote & " & cr & " & quote & "end mouseUp" & quote
   sample tFolder, "button-custom", "button", "set the cTest of tObj to 42"
   sample tFolder, "button-color", "button", "set the backColor of tObj to " & quote & "255,0,0" & quote

   -- Groups
   sample tFolder, "group-plain", "group", ""
   sample tFolder, "group-label", "group", "set the label of tObj to " & quote & "Box" & quote
   sample tFolder, "group-margins", "group", "set the margins of tObj to 10"
   sample tFolder, "group-boundingrect", "group", "set the boundingRect of tObj to " & quote & "0,0,200,200" & quote
   sample tFolder, "group-background", "group", "set the backgroundBehavior of tObj to true"

   -- Fields
   sample tFolder, "field-plain", "field", ""
   sample tFolder, "field-text", "field", "put " & quote & "Hello" & quote & " into field " & quote & "X" & quote & ""
   sample tFolder, "field-twolines", "field", "put " & quote & "Hello" & quote & " & cr & " & quote & "World" & quote & " into field " & quote & "X" & quote & ""
   sample tFolder, "field-bold", "field", "put " & quote & "Hello" & quote & " into field " & quote & "X" & quote & "; set the textStyle of char 1 to 3 of field " & quote & "X" & quote & " to " & quote & "bold" & quote & ""
   sample tFolder, "field-unicode", "field", "put " & quote & "Caf" & quote & " & numToCodepoint(233) into field " & quote & "X" & quote & ""
   sample tFolder, "field-tabs", "field", "set the tabStops of tObj to 40"
   sample tFolder, "field-locked", "field", "set the lockText of tObj to true"

   -- Images, graphics, scrollbars, players
   sample tFolder, "image-plain", "image", ""
   sample tFolder, "image-angle", "image", "set the angle of tObj to 45"
   sample tFolder, "graphic-plain", "graphic", ""
   sample tFolder, "graphic-dashes", "graphic", "set the dashes of tObj to " & quote & "4,2" & quote
   sample tFolder, "graphic-label", "graphic", "set the label of tObj to " & quote & "Shape" & quote
   sample tFolder, "graphic-oval", "graphic", "set the style of tObj to " & quote & "oval" & quote & ""
   sample tFolder, "scrollbar-plain", "scrollbar", ""
   sample tFolder, "scrollbar-thumb", "scrollbar", "set the thumbPosition of tObj to 30"
   sample tFolder, "scrollbar-values", "scrollbar", "set the startValue of tObj to 10; set the endValue of tObj to 50"
   sample tFolder, "player-plain", "player", ""
   sample tFolder, "player-file", "player", "set the filename of tObj to " & quote & "movie.mp4" & quote

   put the version into tVersion
   answer "Saved the sample stacks in " & tFolder & ". OpenXTalk version: " & tVersion
end makeSamples

-- Make one stack named pName, holding one object of kind pKind (or none),
-- run pSetup on it (tObj is the object), save it, and close it.
command sample pFolder, pName, pKind, pSetup
   create stack pName
   set the defaultStack to pName
   if pKind is not empty then
      do "create" && pKind && quote & "X" & quote
      put it into tObj
   end if
   -- OpenXTalk's do takes statements on separate lines, not after ";".
   replace ";" with return in pSetup
   if pSetup is not empty then do pSetup
   save stack (pName) as (pFolder & "/" & pName & ".oxtstack")
   set the destroyStack of stack (pName) to true
   close stack (pName)
end sample
