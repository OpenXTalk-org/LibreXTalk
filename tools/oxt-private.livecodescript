script "PrivateTest"
on startup
   local tErr, tS
   try
      create invisible stack "T"
      set the defaultStack to "T"
      create button "b"
      put "private command hidden" & cr & "write " & quote & "private ran" & quote & " & return to stdout" & cr & "end hidden" & cr into tS
      put "private function secret" & cr & "return 42" & cr & "end secret" & cr & "on useOwn" & cr & "hidden" & cr & "write secret() & return to stdout" & cr & "end useOwn" after tS
      set the script of button "b" to tS
      write "own script:" & return to stdout
      send "useOwn" to button "b"
      set the script of card 1 to "private function cardSecret" & cr & "return 99" & cr & "end cardSecret"
      set the script of button "b" to tS & cr & "on peek" & cr & "write cardSecret() & return to stdout" & cr & "end peek"
      try
         write "from a button on the card:" & return to stdout
         send "peek" to button "b"
      catch tErr
         write "error" && line 1 of tErr & return to stdout
      end try
      write "send:" & return to stdout
      send "hidden" to button "b"
   catch tErr
      write "error" && line 1 of tErr & return to stdout
   end try
   quit 0
end startup
