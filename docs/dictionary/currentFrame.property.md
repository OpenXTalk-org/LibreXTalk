---
name: currentFrame
type: property
layer: object model
status: built
synonyms: frameCount, palindromeFrames, repeatCount
rules: IMG-15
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
```

## Description

`currentFrame` counts from 1. Setting it goes to that frame, and the image plays on from there unless its `repeatCount` is 0. A number past either end goes to that end. `the imageData` and `export` use the frame you set.

`frameCount` is how many frames there are, or 0 when the picture isn't an animated GIF. It can't be set.

`repeatCount` is how often the picture plays again after the first time: -1 (or less) is forever, and 0 stops it at the frame it is at. A GIF is at -1 until you set it, even if its file says to play once, as in OpenXTalk.

`palindromeFrames`, false at first, plays forward, then backward, and so on.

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

## Related

[`import`](import.command.md), [`imageData`](imageData.property.md), [`filename`](filename.property.md)
