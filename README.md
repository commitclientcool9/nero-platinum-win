<h1 align="center">Nero Platinum - Disc Authoring and Media Suite for Windows 10/11</h1>

<p align="center"><i>Nero Platinum bundles video editing, disc burning and authoring, media library management, and backup tools into a single Windows application. The installer registers shell extensions, optical drive access, and background services that operate on local files and attached media. Feature availability depends on the edition and the optical hardware present.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2b8a3e?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Nero Platinum on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://commitclientcool9.github.io/nero-platinum-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Nero Platinum is a multimedia suite for Windows that combines non-linear video editing, disc authoring and burning, a media library manager, and file backup and recovery utilities. The Windows build installs a set of desktop applications and a shared runtime, then exposes disc writing through the optical drive driver stack and file operations through the standard Win32 and shell interfaces. It targets home media workflows: importing camcorder footage, assembling discs, cataloging a local library, and archiving folders to optical or disk targets.

The application integrates with the Windows shell through context menu handlers and a launcher, and with the filesystem through its own project, cache, and log directories under the user profile. Users choose the project format, output disc type or image format, and backup destination; the suite pre-configures encoder defaults, buffer sizes, and burn speed selection based on the detected drive and media. Optical writing depends on the drive firmware and the media inserted, so behavior varies by hardware.

## Capabilities

* Writes data, audio, and video discs to CD, DVD, and Blu-ray media through the installed optical drive.
* Authors menu-driven video discs with chapters, titles, and navigation imported from the timeline editor.
* Captures and edits video clips on a multi-track timeline with transitions, filters, and title overlays.
* Catalogs local audio, video, and photo files into a searchable media library with metadata indexing.
* Creates disc images and mounts or writes them to physical media.
* Backs up selected folders and files to disc, external drives, or image files with scheduled jobs.
* Adds Windows Explorer context menu entries for burning and backup actions on selected files.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2 GHz dual-core | 3 GHz quad-core or higher |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 9 capable | DirectX 11 capable with 1 GB VRAM |
| Storage | 5 GB free space | 20 GB free space on an SSD |
| Optical drive | DVD writer for disc output | Blu-ray writer for BD authoring |

## Format Comparison

| Output format | Typical capacity | Write speed (drive-dependent) | Menu and chapter support | When to pick |
|---|---|---|---|---|
| Audio CD | 700 MB / 80 min | 8x to 48x | No | Legacy car and home CD players |
| DVD-Video | 4.7 GB single layer | 4x to 16x | Yes | Standard set-top DVD players |
| Blu-ray (BDMV) | 25 GB single layer | 2x to 12x | Yes | High-definition playback on BD players |
| ISO image | Limited by target media | N/A (file output) | Yes, if authored as video | Archiving and later burning or mounting |
| Data disc (UDF) | Media capacity | Drive-dependent | No | General file backup to optical media |

Pick a video disc format when the target is a set-top player; pick an ISO image when the output needs to be stored, verified, or written later; pick a data disc when only file storage matters.

## Configuration Reference

Project, cache, and log data live under the user profile and shared program data directories.

| Path | Purpose |
|---|---|
| `%APPDATA%\Nero\Nero Platinum` | User settings, application preferences, and recent project list |
| `%LOCALAPPDATA%\Nero\Cache` | Transcoding and thumbnail cache for the media library |
| `%LOCALAPPDATA%\Nero\Logs` | Burn, encode, and application logs |
| `%PROGRAMDATA%\Nero\Shared` | Shared templates, disc menu assets, and plugin data |
| `%USERPROFILE%\Documents\Nero Projects` | Default location for saved project files |

## Everyday Usage

* Open Nero Burning ROM and drag files into a compilation to build a data or video disc.
* Launch Nero Video and import clips to the timeline, then add chapters before exporting to disc or file.
* Point Nero MediaHome at a folder to index its contents into the library catalog.
* Schedule a Nero BackItUp job to write selected folders to an external drive or image file.

## FAQ

### Does Nero Platinum require an optical drive to work?
No. Video editing, media library management, and backup to disk or image files work without an optical drive. Disc authoring and burning require a compatible writer.

### Can I burn Blu-ray discs with Nero Platinum?
Blu-ray authoring and burning are supported when a Blu-ray writer is installed and the edition includes the feature. Write speed depends on the drive and the media rating.

### Where are burn logs stored if a write fails?
Burn and encode logs are written under `%LOCALAPPDATA%\Nero\Logs`. Check the most recent log for the drive, media, and error codes reported during the failed write.

### Does the media library move or copy my original files?
The library indexes files in place and stores metadata in its own database. Original media files stay where they are unless you explicitly move them.

## Notes

Nero Platinum is a product of Nero AG. Windows, Blu-ray, DVD, and CD are trademarks of their respective owners. Feature availability and system behavior vary by edition, version, and the optical hardware installed.