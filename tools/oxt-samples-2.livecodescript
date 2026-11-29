script "OXT Samples 2"
-- A second set of sample stacks for libreXTalk's OXT reader: every button
-- and graphic style, every menu mode, a group holding controls, an
-- embedded picture, and field scrollbars. Same use as oxt-samples:
-- open it in OpenXTalk Beyond, type makeSamples2 in the message box, and
-- choose an empty folder.

command makeSamples2
   answer folder "Choose an empty folder for the second set of samples:"
   if it is empty then exit makeSamples2
   put it into tFolder

   repeat for each item tStyle in "standard,transparent,opaque,rectangle,roundrect,shadow,checkbox,radioButton,menu"
      sample tFolder, "button-style-" & tStyle, "button", "set the style of tObj to " & quote & tStyle & quote
   end repeat
   repeat for each item tMode in "pulldown,cascade,popup,option,comboBox,tabbed"
      sample tFolder, "menu-mode-" & tMode, "button", "set the style of tObj to " & quote & "menu" & quote & cr & "set the menuMode of tObj to " & quote & tMode & quote & cr & "set the text of tObj to " & quote & "One" & quote & " & cr & " & quote & "Two" & quote
   end repeat
   repeat for each item tStyle in "rectangle,roundrect,oval,line,polygon,curve,regular"
      sample tFolder, "graphic-style-" & tStyle, "graphic", "set the style of tObj to " & quote & tStyle & quote
   end repeat
   sample tFolder, "graphic-points", "graphic", "set the style of tObj to " & quote & "polygon" & quote & cr & "set the points of tObj to " & quote & "10,10" & quote & " & cr & " & quote & "50,10" & quote & " & cr & " & quote & "30,40" & quote
   sample tFolder, "group-children", "group", "create button " & quote & "Inner" & quote & " in tObj" & cr & "create field " & quote & "Note" & quote & " in tObj"
   sample tFolder, "field-vscroll", "field", "set the vScrollbar of tObj to true"
   sample tFolder, "field-hscroll", "field", "set the hScrollbar of tObj to true"
   sample tFolder, "image-png", "image", "set the text of tObj to base64Decode(" & quote & "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==" & quote & ")"
   sample tFolder, "card-two", "", "create card " & quote & "Second" & quote

   put the version into tVersion
   answer "Saved the second set of samples in " & tFolder & ". OpenXTalk version: " & tVersion
end makeSamples2

-- As in oxt-samples: make one stack holding one object, run the setup
-- (one statement per line; tObj is the object), save, and close it.
command sample pFolder, pName, pKind, pSetup
   create stack pName
   set the defaultStack to pName
   if pKind is not empty then
      do "create" && pKind && quote & "X" & quote
      put it into tObj
   end if
   if pSetup is not empty then do pSetup
   save stack (pName) as (pFolder & "/" & pName & ".oxtstack")
   set the destroyStack of stack (pName) to true
   close stack (pName)
end sample
