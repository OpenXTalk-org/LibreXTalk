---
name: record sound
type: command
layer: standard library
status: partial
synonyms: 
helpers: xtRecordSound, startRecording, recordingTarget
rules: REC-1, REC-2, REC-3, REC-4, REC-6
compat: LiveCode, OpenXTalk
platforms: not Windows yet
---

# record sound

Records sound from the microphone.

## Syntax

```syntax
record sound file <path>
record sound <name>
```

## Description

Recording goes on while the script does other things, until [`stop recording`](stop-recording.command.md). With `file`, the sound is then written to that file, in place of one that was there. With a name alone, which is libreXTalk's own, it becomes a new [`audioClip`](audioClip.object.md) in the stack.

The person is asked for the microphone first: by the system on a Mac, by the browser in a web page, and by libreXTalk elsewhere. If they say no, or there is no microphone, nothing is recorded and `the result` says why; it isn't an error.

One recording goes on at a time: a new one ends the one before, and keeps it. [`recordRate`](recordRate.property.md), [`recordSampleSize`](recordSampleSize.property.md), and [`recordChannels`](recordChannels.property.md) say how to record, and [`answer record`](answer-record.command.md) lets the person choose. The sound is always a WAV file, without compression.

- **macOS:** Apple's recorder.
- **Linux:** `arecord`, `parecord`, or `pw-record`, whichever is there.
- **Windows:** not yet; `the result` says so.
- **A web page:** only when it came over https or from this computer, which is the browser's rule.

## Examples

```xtalk norun
record sound "My voice"
if the result is not empty then
  answer the result
else
  wait 3 seconds with messages
  stop recording
  play audioClip "My voice"
end if
```

## Related

[`stop recording`](stop-recording.command.md), [`recording`](recording.property.md), [`answer record`](answer-record.command.md), [`recordLoudness`](recordLoudness.function.md), [`recordInput`](recordInput.property.md)
