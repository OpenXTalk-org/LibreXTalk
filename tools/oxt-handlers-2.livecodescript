script "HandlerKinds2"
on startup
   local tS, tErr
   try
      create invisible stack "T"
      set the defaultStack to "T"
      create button "b"
      put "function foo" & cr & "return 1" & cr & "end foo" & cr & "function Foo" & cr & "return 2" & cr & "end Foo" & cr into tS
      put "getProp bar" & cr & "return 1" & cr & "end bar" & cr & "getProp bar" & cr & "return 2" & cr & "end bar" & cr after tS
      put "on runIt" & cr & "write foo() & return to stdout" & cr & "end runIt" after tS
      set the script of button "b" to tS
      write "duplicate functions, then getProps:" & return to stdout
      send "runIt" to button "b"
      write the bar of button "b" & return to stdout
      set the script of card 1 to "on foo" & cr & "write " & quote & "card command" & quote & " & return to stdout" & cr & "end foo" & cr & "function foo" & cr & "return " & quote & "card function" & quote & cr & "end foo"
      set the script of button "b" to "function foo" & cr & "pass foo" & cr & "end foo" & cr & "on runIt" & cr & "write foo() & return to stdout" & cr & "end runIt"
      write "function passing:" & return to stdout
      send "runIt" to button "b"
   catch tErr
      write "FAILED" && tErr & return to stdout
   end try
   quit 0
end startup
