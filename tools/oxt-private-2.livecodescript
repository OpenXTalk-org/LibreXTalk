script "PrivateTest2"
on say pText
   write pText & return to stdout
end say

-- A button script, from lines written with | for a quote.
on setIt pObj, pScript
   replace "|" with quote in pScript
   set the script of pObj to pScript
   if the result is not empty then say "  compile:" && the result
end setIt

on try1 pLabel, pMessage, pObj
   local tErr
   say pLabel
   try
      send pMessage to pObj
   catch tErr
      say "  error" && line 1 of tErr
   end try
end try1

on startup
   local tB, tC, tP, tErr, tOut
   try
      create invisible stack "T"
      set the defaultStack to "T"
      create button "b"
      put the long id of button "b" into tB
      create button "c"
      put the long id of button "c" into tC
      put the long id of card 1 of stack "T" into tP
      put "write |  " into tOut

      setIt tP, "on foo" & cr & tOut & "card public| & return to stdout" & cr & "end foo"
      setIt tB, "private command foo" & cr & tOut & "button private| & return to stdout" & cr & "pass foo" & cr & "end foo" & cr & "on runIt" & cr & "foo" & cr & "end runIt"
      try1 "1 own private, then pass", "runIt", tB
      try1 "2 send foo from outside, card has a public foo", "foo", tB

      setIt tP, "private command foo" & cr & tOut & "card private| & return to stdout" & cr & "end foo"
      setIt the long id of stack "T", "on foo" & cr & tOut & "stack public| & return to stdout" & cr & "end foo"
      setIt tB, "on runIt" & cr & "foo" & cr & "end runIt"
      try1 "3 private on the card is skipped, stack has a public one", "runIt", tB
      setIt the long id of stack "T", empty
      setIt tP, empty

      setIt tB, "private command foo" & cr & tOut & "private| & return to stdout" & cr & "end foo" & cr & "private function fn" & cr & "return 42" & cr & "end fn" & cr & "on a" & cr & "send |foo| to me" & cr & "end a" & cr & "on b1" & cr & "do |foo|" & cr & "end b1" & cr & "on c1" & cr & tOut & "value | & value(|fn()|) & return to stdout" & cr & "end c1" & cr & "on d1" & cr & "dispatch |foo| to me" & cr & tOut & "dispatch | & it & return to stdout" & cr & "end d1" & cr & "on e1" & cr & tOut & "value me | & value(|fn()|, me) & return to stdout" & cr & "end e1" & cr & "on f1" & cr & "call |foo|" & cr & "end f1"
      try1 "4 send to me", "a", tB
      try1 "5 do", "b1", tB
      try1 "6 value", "c1", tB
      try1 "7 dispatch to me", "d1", tB
      try1 "8 value with me", "e1", tB
      try1 "9 call", "f1", tB

      setIt tB, "private command foo" & cr & tOut & "private| & return to stdout" & cr & "end foo" & cr & "on foo" & cr & tOut & "public| & return to stdout" & cr & "end foo" & cr & "on runIt" & cr & "foo" & cr & "end runIt"
      try1 "10 private first, then public: own call", "runIt", tB
      try1 "10 private first, then public: send", "foo", tB
      setIt tB, "on foo" & cr & tOut & "public| & return to stdout" & cr & "end foo" & cr & "private command foo" & cr & tOut & "private| & return to stdout" & cr & "end foo" & cr & "on runIt" & cr & "foo" & cr & "end runIt"
      try1 "11 public first, then private: own call", "runIt", tB
      try1 "11 public first, then private: send", "foo", tB

      -- Script locals of a behavior: one set, or one for each object?
      create button "beh"
      setIt the long id of button "beh", "local sN = 5" & cr & "on bump" & cr & "add 1 to sN" & cr & tOut & "| & the short name of me && sN & return to stdout" & cr & "end bump"
      setIt tB, empty
      setIt tC, empty
      set the behavior of tB to the long id of button "beh"
      set the behavior of tC to the long id of button "beh"
      try1 "12 behavior locals", "bump", tB
      try1 "12", "bump", tB
      try1 "12", "bump", tC

      -- A script local declared below the handler that uses it.
      set the behavior of tB to empty
      setIt tB, "on runIt" & cr & tOut & "[| & sLate & |]| & return to stdout" & cr & "end runIt" & cr & "local sLate = 5"
      try1 "13 local declared below", "runIt", tB
   catch tErr
      say "FAILED" && tErr
   end try
   quit 0
end startup
