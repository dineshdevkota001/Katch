# Katch

<p align="center">
  <a href="https://flatpark.org/apps/com.dineshdevkota001.katch/"><img src="assets/badges/get-it-on-flatpark.svg" alt="Get it on FlatPark" height="56"></a>
  <a href="https://github.com/Linuxuser67/Grab/releases/latest"><img src="assets/badges/github-releases.svg" alt="Download the latest stable release from GitHub" height="56"></a>
</p>

**A download manager for KDE.**

Download files, videos, music, image galleries, and live streams from one focused app.

![Katch showing active downloads and a live recording](screenshots/dark-live.png)

## What you can do

- **Download faster** — download large files with aria2c (wget fallback) and resume interrupted downloads.
- **Save videos and music** — use [yt-dlp](https://github.com/yt-dlp/yt-dlp) to extract media from supported websites.
- **Download galleries** — use [gallery-dl](https://codeberg.org/mikf/gallery-dl) to save images and collections from supported sites.
- **Record live streams** — capture streams while they are still broadcasting.
- **Send downloads from your browser** — use the companion extension with Firefox and Chromium-based browsers.
- **Stay in your flow** — a clean, keyboard-friendly interface made for the KDE desktop.

## Supported websites

Katch integrates two upstream extractors for broad website support:

- **Video and audio:** [yt-dlp](https://github.com/yt-dlp/yt-dlp) — see its [supported sites list](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md).
- **Image galleries and collections:** [gallery-dl](https://codeberg.org/mikf/gallery-dl) — see its [supported sites list](https://github.com/mikf/gallery-dl/blob/master/docs/supportedsites.md).

These lists are maintained by the upstream projects and can change over time. A site appearing in a list does not guarantee that every URL or feature will work; website changes, authentication requirements, and access restrictions can affect availability.

## Screenshots

| Downloads |
|---|
| ![Active downloads](screenshots/dark-downloads.png) |

![Add a download and choose a media format](screenshots/dark-new-download.png)

## Get Katch

[Browse the latest releases](https://github.com/Linuxuser67/Grab/releases)

Send browser downloads straight to Katch with the [browser extension](https://github.com/Linuxuser67/Grab-browser-extension). The `katch://` pairing path is an ABI break from the previous `grab://` handler.
