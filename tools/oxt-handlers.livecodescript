script "HandlerKinds"
on report pWhat
   write pWhat & return to stdout
end report

on tryDo pLabel, pScript
   local tErr
   put empty into gOut
   try
      do pScript
      report pLabel & ": ok" && the result
   catch tErr
      report pLabel & ": ERROR" && line 1 of tErr
   end try
end tryDo

on setIt pLabel, pScript
   set the script of button "b" of stack "T" to pScript
   report pLabel & " compile result: [" & the result & "]"
end setIt

on startup
   local tS, tErr, tV
   report "engine" && the version && the buildNumber && the environment
   try
      create invisible stack "T"
      set the defaultStack to "T"
      create button "b"
      -- 1: command + function + getProp + setProp with one name
      put "on foo" & cr & "write " & quote & "command" & quote & " & return to stdout" & cr & "end foo" & cr into tS
      put "function foo" & cr & "return " & quote & "function" & quote & cr & "end foo" & cr after tS
      put "getProp foo" & cr & "return " & quote & "getProp" & quote & cr & "end foo" & cr after tS
      put "setProp foo v" & cr & "write " & quote & "setProp" & quote & " & return to stdout" & cr & "end foo" & cr after tS
      put "on runIt" & cr & "foo" & cr & "write foo() & return to stdout" & cr & "end runIt" & cr after tS
      setIt "1 all four", tS
      tryDo "1 runIt", "send runIt to button 1 of stack" && quote & "T" & quote
      tryDo "1 send foo", "send foo to button 1 of stack" && quote & "T" & quote
      report "1 prop:" && the foo of button "b" of stack "T"
      set the foo of button "b" of stack "T" to 3
      -- 2: two commands with one name
      put "on foo" & cr & "write " & quote & "first" & quote & " & return to stdout" & cr & "end foo" & cr into tS
      put "on FOO" & cr & "write " & quote & "second" & quote & " & return to stdout" & cr & "end FOO" & cr after tS
      setIt "2 two commands", tS
      tryDo "2 send foo", "send foo to button 1 of stack" && quote & "T" & quote
      -- 3: only a function, sent or called as a command
      put "function foo" & cr & "write " & quote & "function ran" & quote & " & return to stdout" & cr & "return 1" & cr & "end foo" & cr into tS
      put "on runIt" & cr & "foo" & cr & "end runIt" & cr after tS
      setIt "3 function only", tS
      tryDo "3 command call", "send runIt to button 1 of stack" && quote & "T" & quote
      tryDo "3 send foo", "send foo to button 1 of stack" && quote & "T" & quote
      -- 4: only a command, called as a function
      put "on foo" & cr & "write " & quote & "command ran" & quote & " & return to stdout" & cr & "return 1" & cr & "end foo" & cr into tS
      put "on runIt" & cr & "get foo()" & cr & "end runIt" & cr after tS
      setIt "4 command only", tS
      tryDo "4 function call", "send runIt to button 1 of stack" && quote & "T" & quote
      -- 5: command near, function farther along the path; and pass
      set the script of card 1 of stack "T" to "function foo" & cr & "return " & quote & "card function" & quote & cr & "end foo" & cr & "on foo" & cr & "write " & quote & "card command" & quote & " & return to stdout" & cr & "end foo"
      put "on foo" & cr & "write " & quote & "button command" & quote & " & return to stdout" & cr & "pass foo" & cr & "end foo" & cr into tS
      put "on runIt" & cr & "write foo() & return to stdout" & cr & "foo" & cr & "end runIt" & cr after tS
      setIt "5 split on path", tS
      tryDo "5 runIt", "send runIt to button 1 of stack" && quote & "T" & quote
   catch tErr
      report "FAILED" && tErr
   end try
   quit 0
end startup
