---
name: webVideo
type: object
layer: standard library, backend
status: partial
synonyms: webVideos
rules: PLY-9
compat: libreXTalk
platforms: web
---

# webVideo

A player for a video site's page: YouTube, Vimeo, or Dailymotion. A standard kind defined in the standard library with `part webVideo extends player`, so it has every property and message of a [`player`](player.object.md).

## Syntax

```syntax
create webVideo ["<name>"]
set the filename of webVideo <p> to <a video page's web address>
start webVideo <p>
stop webVideo <p>
```

## Description

Its `filename` is the address of a video's page, as you would share it: `https://www.youtube.com/watch?v=...`, `https://youtu.be/...`, `https://vimeo.com/...`, or `https://www.dailymotion.com/video/...`. The page shows that site's own embedded player, with the site's own controls (their terms keep their controls and branding; the player's `showController` and our controller don't apply), and drives it through the site's embedding interface (PLY-9).

`start` and `stop`, `paused`, `currentTime` (setting it seeks), `playLoudness`, `playRate` (YouTube and Vimeo), `looping`, and `callbacks` go to the site's player; it reports `duration`, and `currentTime` where playing paused or stopped, in `timeScale` units (1000 a second), and sends `playStarted`, `playPaused`, and `playStopped`, as a player does.

YouTube's is its privacy-enhanced player (youtube-nocookie.com). The media never leaves the site's player: nothing is downloaded.

It uses the network, so it needs user level 6, as web addresses in `url` do (URL-3): below that, it shows a note instead. An address none of the sites has sends `playerError` with "not a video site's page".

Not yet: the selection (`startTime`, `endTime`), `loadedTime`, `mediaTypes`, and other sites; programs without a screen keep the properties and play nothing.

## Examples

```xtalk
create webVideo "Clip"
set the filename of webVideo "Clip" to "https://youtu.be/aqz-KE-bpKQ"
put the paused of webVideo "Clip" && the timeScale of webVideo "Clip"
```

```output
true 1000
```

## Related

[`player`](player.object.md), [`browser`](browser.object.md), [`part`](part.control.md)
