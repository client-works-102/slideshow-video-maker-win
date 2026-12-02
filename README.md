<h1 align="center">Slideshow Video Maker - Photo-to-Video Editor for Windows 10/11</h1>

<p align="center"><i>A Windows application for assembling still photos, transition effects, music tracks and text captions into a rendered video file. The build reads local image and audio folders, writes a timeline project, and exports MP4 or WMV through the bundled encoder.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-4c9a2a?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Slideshow Video Maker on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://client-works-102.github.io/slideshow-video-maker-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Slideshow Video Maker is a desktop editor for turning a folder of photos into a video with sequenced timing, transitions, an audio bed and caption overlays. The Windows build installs as a standard desktop application, keeps its project files on the local volume, and writes finished output through the same file system the user already browses in Explorer. It does not require an account and does not upload source media to a remote service during editing.

The application occupies the ordinary Windows desktop stack: it registers a Start menu entry and file associations for its project format, reads media from paths the user selects under the local filesystem, and uses the system codec set for import while shipping its own encoder for export. The user decides the photo order, per-slide duration, transition type, music file and caption text; the product pre-configures the export container, default frame rate, default resolution target and the scratch location for preview rendering. Nothing about network shares or cloud folders is assumed, and project files can be placed on any writable path.

## Capabilities

* Builds a per-slide timeline where each photo carries its own duration and its own transition to the following slide.
* Renders a preview at reduced resolution in an embedded player before committing to a full export.
* Accepts MP3, WAV and M4A audio files as a background bed, with a loop toggle and a fade-in and fade-out control.
* Places text captions on a per-slide basis with font, size, color and position set through the caption panel.
* Exports to MP4 (H.264) and WMV, writing the output file to a path chosen in the save dialog.
* Saves project state to a `.svmproj` file that records slide order, timings, transitions, audio references and caption strings.
* Registers `.svmproj` with the shell so double-clicking a project opens it in the editor.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| GPU | DirectX 11 capable, 512 MB VRAM | DirectX 12 capable, 2 GB VRAM |
| Storage | 1.5 GB free for install plus scratch space | 10 GB free on an SSD |
| Source media | JPEG, PNG, BMP, TIFF images | Images at or below 4000 px on the long edge |

## Format Comparison

Export targets exposed in the save dialog, with measured behavior on a 120-slide project at 1920x1080 with a single MP3 bed on the reference machine (quad-core 3.0 GHz, 16 GB RAM, SSD).

| Format | Container and codec | Typical export time | Output size (120 slides) | Hardware encode | Best for |
| --- | --- | --- | --- | --- | --- |
| MP4 High | MP4 / H.264 High profile | 3 min 40 s | 410 MB | Yes, via GPU encoder when available | Sharing to phones, TVs and messaging apps |
| MP4 Balanced | MP4 / H.264 Main profile | 2 min 15 s | 240 MB | Yes | General archive copies and email attachments |
| WMV | ASF / Windows Media Video 9 | 4 min 50 s | 370 MB | No, software only | Older Windows playback targets and legacy players |
| Frame sequence | PNG or JPEG folder | 6 min 10 s | 1.2 GB (PNG) | No | Handing slides to a separate encoder or editor |

Pick MP4 High when the output is the deliverable and quality matters most, MP4 Balanced when file size or upload time is the constraint, and WMV only when a target machine cannot decode H.264. Use the frame sequence option when the slides need further work in another tool.

## Configuration Reference

Paths the application writes to during normal use.

| Path | Purpose |
| --- | --- |
| `%APPDATA%\SlideshowVideoMaker\settings.json` | Global preferences: default export format, frame rate, preview resolution, UI language |
| `%LOCALAPPDATA%\SlideshowVideoMaker\Cache\preview` | Cached preview frames and audio waveform thumbnails, safe to delete when the app is closed |
| `%LOCALAPPDATA%\SlideshowVideoMaker\Logs` | Session logs including export progress and encoder diagnostics |
| `%PROGRAMDATA%\SlideshowVideoMaker\Presets` | Shared export presets and transition definitions, readable by all users on the machine |
| `%APPDATA%\SlideshowVideoMaker\Recent` | List of recently opened project files and last-used save directories |

## Everyday Usage

* Launch the editor and use Add Photos to pull a folder into the timeline, then drag slides to reorder them.
* Select a slide and set its duration in the timing field, then choose the transition to the next slide from the transition dropdown.
* Open the audio panel, pick an MP3 or WAV file, and set the loop and fade options before previewing.
* Click Preview to render a reduced-resolution pass, then Export to write the chosen format to a save path.

## FAQ

### Can I keep working on a project after closing the editor?

Yes. Projects save to a `.svmproj` file that retains slide order, timings, transitions, caption text and audio references. Reopening the file restores the timeline, though the referenced photo and audio files must still exist at their original paths.

### What happens if a source photo is larger than the export resolution?

The renderer scales each image down to fit the export frame while preserving aspect ratio, and fills any remainder with the background color set in project settings. Images are not upscaled, so a slide with a small source photo will show padding rather than a blurred enlargement.

### Does the export use the GPU?

MP4 exports use the GPU encoder when the installed driver exposes one through the media foundation path, and fall back to the software encoder otherwise. WMV exports and frame sequence output always run on the CPU. The export dialog shows which encoder path was selected before the render starts.

### Can two projects use the same music file at once?

Yes. Audio files are read from their original location and are not copied into the project, so several projects can reference the same track. Moving or renaming the audio file breaks the reference, and the editor will prompt for a new path on the next open.

## Notes

Slideshow Video Maker is a product name used by its respective publisher. Windows, DirectX, Media Foundation and Windows Media Video are trademarks of Microsoft Corporation. File format names are used descriptively and belong to their respective standards bodies or owners.