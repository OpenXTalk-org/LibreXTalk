---
name: AVMIDIPlayerLoad
type: command
layer: standard library, host
status: built
synonyms: AVMIDIPlayerLoadURLs, AVMIDIPlayerPlay, AVMIDIPlayerStop, AVMIDIPlayerIsPlaying, AVMIDIPlayerSetRate, AVMIDIPlayerDuration, AVMIDIPlayerGetCurrentPosition, AVMIDIPlayerSetCurrentPosition, AVMIDIPlayerInitCallback, AVMIDIPlayerRemoveCallback, AVMIDIPlayerPlayWithCallback
rules: PLY-17, PLY-18
compat: OpenXTalk (the AVMIDIPlayer extension)
platforms: macOS
---

# AVMIDIPlayerLoad

Loads a MIDI file and a sound bank into macOS's own MIDI player.

## Syntax

```syntax
AVMIDIPlayerLoad <MIDI file> [, <bank path>]
AVMIDIPlayerPlay
AVMIDIPlayerStop
AVMIDIPlayerSetRate <rate>
AVMIDIPlayerSetCurrentPosition <seconds>
AVMIDIPlayerDuration()
AVMIDIPlayerGetCurrentPosition()
AVMIDIPlayerIsPlaying()
AVMIDIPlayerInitCallback
AVMIDIPlayerPlayWithCallback
AVMIDIPlayerRemoveCallback
```

## Description

The names of the AVMIDIPlayer extension for OpenXTalk, for scripts that use it, the General Music library among them; `the loadedExtensions` has it where the system has this player. To play notes, [`play`](play.command.md) is simpler.

With no bank, [`the defaultSoundBank`](defaultSoundBank.property.md) plays. The loaded music starts with `AVMIDIPlayerPlay`, stops where it is with `AVMIDIPlayerStop`, and goes on from there; places and lengths are in seconds, and a rate of 2 is twice as fast. `AVMIDIPlayerLoadURLs` takes `file://` addresses instead of paths.

After `AVMIDIPlayerInitCallback`, this stack gets an `AVMIDIPlayerStopped` message when the music ends or is stopped, within a tenth of a second; `AVMIDIPlayerRemoveCallback` ends that. `AVMIDIPlayerPlayWithCallback` is the two in one: it asks for the message, then plays.

On other systems, and in web pages, these do nothing and give empty.

## Examples

```xtalk norun
AVMIDIPlayerLoad "/Music/song.mid"
AVMIDIPlayerSetRate 1.0
AVMIDIPlayerPlay
put AVMIDIPlayerDuration()
```

## Related

[`play`](play.command.md), [`makeSMF`](makeSMF.command.md)
