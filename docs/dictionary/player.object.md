---
name: player
type: object
layer: standard library, backend
status: partial
synonyms: players, looping, showController, playLoudness, currentTime, duration, callbacks, start, stop, playStarted, playStopped, playPaused, timeScale, startTime, endTime, playSelection, showSelection, loadedTime, mediaTypes, trackCount, mirrored, showBadge, currentTimeChanged, selectionChanged
rules: PRT-11, PLY-1, PLY-2, PLY-4, PLY-5, PLY-7, PLY-8, PLY-10, PLY-11
compat: LiveCode, OpenXTalk (checked against OXT-Beyond's dictionary, 2026-12-22)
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

Properties: `filename` (what to play; the media is not stored in the stack), `paused` (true until started), `looping`, `showController` (the backend's play controls), `showBadge` (with the controller hidden, a small badge that shows it when clicked, PLY-11), `mirrored` (the picture flipped left to right, PLY-10), `playLoudness` (0 to 100), `playRate`, `currentTime` (setting it moves the playhead, and the backend reports where playing paused or stopped), `duration` (reported by the backend once it knows), `loadedTime` (how far it can play yet), `startTime` and `endTime` (the selection; an endTime of 0 is none), `playSelection` (only the selection plays), `showSelection` (the controller shows it, and Shift-dragging the playhead sets it, sending `selectionChanged`), and `callbacks`: one line per message to send while playing, a time and a message, as `2500,showTitle` (PLY-1).

Every time is counted in the player's `timeScale`, its intervals a second, as in OpenXTalk (PLY-4): 1000 in a web page, so times are milliseconds; `the duration of player 1 / the timeScale of player 1` is its length in seconds.

The controller (PLY-5) is the same in every browser, as QuickTime's: sound (a click mutes), play and pause, the scrubber, showing what has loaded and the selection, with the playhead to drag (sending `currentTimeChanged`), and a step back and forward.

`start player` sets `paused` to false and sends `playStarted`; `stop player` sets it to true and sends `playStopped`. When the person uses the controls, the player sends `playStarted` and `playPaused`, and `playStopped` when the media ends.

In a web page a player is a video element (PLY-2: native builds will use the system's media framework) (it plays sound files too); the page keeps it between redraws, so it goes on playing. A picked file plays from memory. Browsers start playing only after the person has used the page, so start a player from a click; if the browser refuses, `paused` goes back to true. Programs without a screen keep the properties and play nothing.

`mediaTypes` says what the media holds, `video` and `audio` by commas, and `trackCount` how many kinds (PLY-7), as far as the browser tells: Chrome tells of sound in a video only once some has played.

A live stream has no length: its `duration` is empty, and the scrubber spans what the browser still holds, so you can go back over what has played; LIVE goes back to the live edge (PLY-8).

Not yet: native backends.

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

[`webVideo`](webVideo.object.md), [`browser`](browser.object.md), [`part`](part.control.md)
