---
name: player
type: object
layer: standard library, backend
status: partial
synonyms: players, start, stop, playStarted, playStopped, playPaused
rules: PRT-11, PLY-1
compat: LiveCode, OpenXTalk (names as remembered; to check)
platforms: all
---

# player

Plays a sound or a video file. A standard kind defined in the standard library with `part player extends part`.

## Syntax

```syntax
create player ["<name>"]
set the filename of player <p> to <path or web address>
start player <p>
stop player <p>
```

## Description

Properties: `filename` (what to play; the media is not stored in the stack), `paused` (true until started), `looping`, `showController` (the backend's play controls), `playLoudness` (0 to 100), `playRate`, `currentTime` (seconds; setting it moves the playhead, and the backend reports where playing paused or stopped), `duration` (seconds, reported by the backend once it knows), and `callbacks`: one line per message to send while playing, seconds and a message, as `2.5,showTitle` (PLY-1; LiveCode counts in its timeScale's units instead, to check).

`start player` sets `paused` to false and sends `playStarted`; `stop player` sets it to true and sends `playStopped`. When the person uses the controls, the player sends `playStarted` and `playPaused`, and `playStopped` when the media ends.

In a web page a player is a video element (it plays sound files too); the page keeps it between redraws, so it goes on playing. A picked file plays from memory. Browsers start playing only after the person has used the page, so start a player from a click; if the browser refuses, `paused` goes back to true. Programs without a screen keep the properties and play nothing.

Not yet: `startTime` and `endTime`, and native backends.

## Examples

```xtalk
on playStarted
  put "started"
end playStarted
create player "Song"
start player "Song"
put the paused of player "Song"
```

```output
started
false
```

## Related

[`browser`](browser.object.md), [`part`](part.control.md)
