# Messages and time

Everything in libreXTalk happens because of a **message**. When you click a button, the button gets a `mouseUp` message. A script tells an object what to do with a message by having a **handler** for it.

## Handlers

A handler starts with `on` and the message's name, and ends with `end` and the name:

```xtalk
create button "Hello"
set the script of button "Hello" to "on mouseUp; put " & quote & "Hello there" & quote & "; end mouseUp"
send "mouseUp" to button "Hello"
```

```output
Hello there
```

In a real stack you would type the script into the button's script editor, and click the button instead of using `send`.

If the button has no `mouseUp` handler, the message travels on: to the card, then the stack. That way, one handler in the card's or stack's script can serve every button on it. Inside the handler, `the target` says which object the message was first sent to.

```xtalk
create button "Red"
create button "Blue"
set the script of this card to "on mouseUp; put the short name of the target; end mouseUp"
send "mouseUp" to button "Red"
send "mouseUp" to button "Blue"
```

```output
Red
Blue
```

A handler can let a message carry on along the way with [`pass`](../dictionary/pass.command.md), and [`dispatch`](../dictionary/dispatch.command.md) sends a message and then tells you, in `it`, whether anything handled it.

```xtalk
dispatch "somethingNobodyHandles" to this card
put it
```

```output
unhandled
```

Handlers every stack can use go in a library. A script-only library is a text file starting `script "name"`, the way OpenXTalk saves one; [`load extension`](../dictionary/load-extension.command.md) puts its handlers in the message path after the stack, and `unload extension` takes them out. Here the library's text is given directly with `from data`:

```xtalk
load extension from data ("script" && quote & "com.example.shout" & quote & return & "function shout pText" & return & "return toUpper(pText)" & return & "end shout")
put shout("hello")
unload extension "com.example.shout"
```

```output
HELLO
```

A package folder, or an extension folder as OpenXTalk installs one, loads the same way with `from file`, and so does its zipped form: an `.xtpkg`, or an OpenXTalk or LiveCode `.lce`, read without unpacking it.

## Doing something later

`send ... in` sends a message after a while, and your script carries on at once:

```xtalk
set the script of this card to "on remind; put " & quote & "Time's up" & quote & "; end remind"
send "remind" to this card in 2 seconds
put "Timer set"
wait 3 seconds with messages
```

```output
Timer set
Time's up
```

The `pendingMessages` lists the messages still waiting to be sent, and `cancel` takes one back. See [`send`](../dictionary/send.command.md), [`pendingMessages`](../dictionary/pendingMessages.function.md) and [`cancel`](../dictionary/cancel.command.md).

## Waiting

[`wait`](../dictionary/wait.command.md) pauses your handler: `wait 2 seconds`, `wait until the mouse is up`. While a plain `wait` runs, clicks and other messages wait too.

Add `with messages` to keep the stack working while your handler waits: clicks run their handlers, and messages sent with `send ... in` arrive. Your handler goes on when its time is up.

```xtalk
global gStep
put "waiting" into gStep
set the script of this card to "on stepAlong; global gStep; put " & quote & "step" & quote & " into gStep; end stepAlong"
send "stepAlong" to this card in 1 second
wait until gStep is "step" with messages
put "The handler ran while we waited"
```

```output
The handler ran while we waited
```

## Dates as people write them

[`the date`](../dictionary/date.function.md) is always in the American form, so a script can rely on it. To show a date as the person using your stack writes it, in their language and order, ask for the system's:

```xtalk
put the long system date
```

To have that for every date in a handler, set [`the useSystemDate`](../dictionary/useSystemDate.property.md) to true at its start.

## Moving things

[`move`](../dictionary/move.command.md) slides an object to a point, or along a list of points, over a time:

```xtalk
create button "Ball"
set the rect of button "Ball" to "0,0,20,20"
move button "Ball" to 110,10 in 10 ticks
put the loc of button "Ball"
```

```output
110,10
```

That waits until the move is done. Add `without waiting` and your script carries on at once, while the object moves by itself. When it gets there, it is sent [`moveStopped`](../dictionary/moveStopped.message.md), so a handler can carry on from there. [`stop moving`](../dictionary/stop-moving.command.md) stops it where it is.

```xtalk
create button "Ball"
set the rect of button "Ball" to "0,0,20,20"
set the script of button "Ball" to "on moveStopped; put " & quote & "Arrived at " & quote & " & the loc of me; end moveStopped"
move button "Ball" to 100,10 in 10 ticks without waiting
put "On its way"
wait 20 ticks with messages
```

```output
On its way
Arrived at 100,10
```

The Tour's Motion card does the same with a ball that follows a path, and a button to stop it.

## Hearing about changes

A palette often shows something about another stack: which brush is chosen, or which object is selected. It needn't keep asking. It [subscribes](../dictionary/subscribe.command.md) to a topic, and whatever makes the change [publishes](../dictionary/publish.command.md) it, without knowing who listens:

```xtalk
create stack "Status"
set the script of this stack to "on showBrush pTopic, pBrush; put pTopic && pBrush; end showBrush"
palette stack "Status"
subscribe stack "Status" to "brush" with message "showBrush"
publish "brush" with "Round"
publish "brush" with "Square"
```

```output
brush Square
```

The palette is told once, when your script has finished, so however much the script changes, the palette is drawn again only once. The engine publishes some topics itself, such as `selection` and `stacks`.

## Finding out what a script does

In the IDE, click in the narrow column beside a line number of a script: a red dot marks a **breakpoint**. When the script gets there, it stops before that line, and the Debugger shows the handlers that are running and what their variables hold. Your own stacks stand still meanwhile.

- **Step Over** runs the line and stops at the next one. **Step Into** also stops inside a handler the line calls, and **Step Out** goes on until this handler is done.
- **Continue** goes on to the next breakpoint. **Stop**, or Command-period, ends the script.
- Double-click a variable to give it another value.

[`breakpoint`](../dictionary/breakpoint.command.md) in a script does the same, and can wait for what you are looking for. Outside the IDE it does nothing:

```xtalk
repeat with i = 1 to 3
  if i * i > 5 then breakpoint
end repeat
put "done"
```

```output
done
```

## Playing music

[`play`](../dictionary/play.command.md) plays notes: a letter, an octave (`4` begins at middle C), and a length (`w` whole, `h` half, `q` quarter, `e` eighth). Name an instrument, and a synthesizer plays it, chords in parentheses too. On macOS it is the system's own; on Windows and Linux it is one of ours, which needs a sound bank (an `.sf2` file); in a web page it is a small one, which sounds more electronic:

```xtalk norun
play "flute" "c5q d e c"
play "c4q e g (c e g)h" with instrument "Nylon Guitar" tempo 90
```

There are 128 instruments, by name, part of a name, or number:

```xtalk
put line 1 to 3 of gsInstrumentNames()
put gsInstrumentNumber("distorted")
```

```output
Acoustic Grand Piano
Bright Acoustic Piano
Electric Grand Piano
31
```

To hear them from a sound bank of your own, add `from soundBank "/path/to/Bank.sf2"`, or set [`the defaultSoundBank`](../dictionary/defaultSoundBank.property.md) once.

## Recording sound

[`record sound`](../dictionary/record-sound.command.md) listens to the microphone until [`stop recording`](../dictionary/stop-recording.command.md), and keeps the sound in the stack as an audioClip with the name you give. The person is asked first; if they say no, `the result` says so.

```xtalk norun
on mouseUp
  if the recording then
    stop recording
    play audioClip "Take 1"
  else
    record sound "Take 1"
    if the result is not empty then answer the result
  end if
end mouseUp
```

For music, `set the recordRate to 44.1` and `set the recordSampleSize to 16` first, or let the person choose with [`answer record`](../dictionary/answer-record.command.md). To get a file instead, write `record sound file "take.wav"`.

## MIDI instruments

A stack can play a synthesizer and hear a keyboard. [`midiOutputPorts`](../dictionary/midiOutputPorts.function.md) lists what is connected, and the first is port 0:

```xtalk norun
on mouseUp
  put midiOpenOutput(0) into tPort
  midiNoteOn tPort, 1, 60, 100
  wait 500 milliseconds
  midiNoteOff tPort, 1, 60, 64
  midiClose tPort
end mouseUp
```

If a note is left hanging, [`midiPanic`](../dictionary/midiPanic.command.md) silences everything. It makes a good Stop button.

To hear one, name a handler when you open the port; it is sent each message as it comes:

```xtalk norun
on openCard
  get midiOpenInput(0, "gotMIDI")
end openCard

on gotMIDI pPort, pEvent
  if pEvent["kind"] is "noteOn" then put pEvent["data1"] into field "Note"
end gotMIDI
```

To keep what is played, use [`midiStartRecording`](../dictionary/midiStartRecording.command.md) and [`midiStopRecording`](../dictionary/midiStopRecording.function.md). Each message in the take has its time in milliseconds from the start, and [`midiTakeToMIDIData`](../dictionary/midiTakeToMIDIData.function.md) makes a MIDI file of it:

```xtalk norun
on stopAndSave
  global gPort
  put midiStopRecording(gPort) into tTake
  put midiTakeToMIDIData(tTake) into url "binfile:~/Desktop/My Take.mid"
end stopAndSave
```

[`midiPlayTake`](../dictionary/midiPlayTake.command.md) plays a take to an instrument, and [`midiTakeFromMIDIData`](../dictionary/midiTakeFromMIDIData.function.md) makes one of a MIDI file:

```xtalk norun
on playFile pPort
  put url "binfile:~/Desktop/My Take.mid" into tData
  midiPlayTake pPort, midiTakeFromMIDIData(tData)
end playFile
```

If a port can't be opened, the answer is 0 and [`midiLastError()`](../dictionary/midiLastError.function.md) says why. On a web page the browser asks the person first, and Safari has no MIDI.

## Speaking

[`speak`](../dictionary/speak.command.md) reads text aloud with the voices your system or browser has. The script goes on while it speaks:

```xtalk norun
speak "Hello, " & field "Name"
speak "The talking Mac" with voice "Fred"
```

[`speechVoices`](../dictionary/speechVoices.function.md) lists the voices. If your Linux system sounds like a robot, set up Speech Dispatcher with a better voice, such as Piper's, and `speak` uses it.
