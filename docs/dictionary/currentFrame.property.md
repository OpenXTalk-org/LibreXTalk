---
name: currentFrame
type: property
layer: object model
status: built
synonyms: frameCount, frameDurations, palindromeFrames, playRate, repeatCount
helpers: xtFrameData, xtSetFrameData
rules: IMG-15, IMG-20, IMG-21
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# currentFrame

The frame an animated GIF in an image is at, and how it plays.

## Syntax

```syntax
set the currentFrame of <image> to <number>
put the frameCount of <image>
set the repeatCount of <image> to <number>
set the palindromeFrames of <image> to {true | false}
set the frameDurations of <image> to <milliseconds, one a line>
set the playRate of <image> to <number>
the {text | imageData | alphaData | maskData} of frame <number> of <image>
set the {text | imageData | alphaData | maskData} of frame <number> of <image> to <data>
```

## Description

`currentFrame` counts from 1. Setting it goes to that frame, and the image plays on from there unless its `repeatCount` is 0. A number past either end goes to that end. `the imageData` and `export` use the frame you set.

`frameCount` is how many frames there are, or 0 when the picture isn't an animated GIF. It can't be set.

`repeatCount` is how often the picture plays again after the first time: -1 (or less) is forever, and 0 stops it at the frame it is at. A GIF is at -1 until you set it, even if its file says to play once, as in OpenXTalk.

`palindromeFrames`, false at first, plays forward, then backward, and so on.

`frameDurations` is how long each frame shows, in milliseconds, one a line. An empty line, or none, leaves a frame the time its file gives it; set it to empty to give them all back. A GIF counts in hundredths of a second, so that is how closely the times are kept.

`playRate`, 1 at first, plays it faster or slower: 2 is twice as fast, 0.5 half as fast. It must be more than 0; to stop it, set the `repeatCount` to 0. Both are from OXT-Beyond, which doesn't save them with the stack; libreXTalk does.

**One frame** can be read and changed by itself (IMG-20), whichever one the image is at. A frame is the whole picture as it looks then, even if the file keeps only what moved. `the text of frame 3` is a GIF file of that frame, for another image, and can be set to any picture file; `the imageData of frame 3` is its pixels, as [`imageData`](imageData.property.md) gives them. Changing a frame leaves the others, their times, and the repeats as they were. A negative number counts from the end. Reading a frame that isn't there gives empty; setting one is an error. A picture that doesn't move is its own frame 1. This is libreXTalk's own.

These are for a GIF kept in the stack, not one shown from a file by [`filename`](filename.property.md). Without an animated GIF, `currentFrame` is 1 and setting it does nothing.

## Examples

```xtalk
create image "Car"
put the frameCount of image "Car" && the currentFrame of image "Car"
```

```output
0 1
```

```xtalk norun
-- Step through the frames by hand.
set the repeatCount of image "Car" to 0
repeat with i = 1 to the frameCount of image "Car"
  set the currentFrame of image "Car" to i
  wait 200 milliseconds
end repeat
```

```xtalk norun
-- Put the third frame in an image of its own, then swap two frames.
set the text of image "Still" to the text of frame 3 of image "Car"
put the text of frame 1 of image "Car" into tFirst
set the text of frame 1 of image "Car" to the text of frame 2 of image "Car"
set the text of frame 2 of image "Car" to tFirst
```

## Related

[`import`](import.command.md), [`imageData`](imageData.property.md), [`filename`](filename.property.md)
