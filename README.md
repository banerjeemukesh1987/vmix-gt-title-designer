<h1 align="center">Vmix Gt Title Designer - Broadcast Title Graphics Builder for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2b8a3e?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Vmix Gt Title Designer - broadcast title graphics, live production titles, GT title export, vmix title designer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vmix Gt Title Designer on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Open the Setup Guide</h2>

<p align="center">
  <a href="https://banerjeemukesh1987.github.io/vmix-gt-title-designer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release
​
* Added a batch export option in the File menu that writes every open title to PNG, PNG sequence, and .gt Title files in one pass.
* Fixed a crash when reopening a project containing linked image files whose source folder had been moved or renamed.
* Improved canvas redraw performance on large title layouts by caching static layers between edits.
* Updated the bundled FFmpeg runtime to 7.1 and the XML serializer to the current .NET 9 build.
* Removed the legacy "Compatibility Preview" toggle from the View menu; the standard preview now handles all export formats.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2026.2 | 2026-02-09 | Batch export, redraw caching, FFmpeg 7.1 |
| 2026.1 | 2026-01-12 | .gt Title import, alignment guides, crash fixes |
| 2025.4 | 2025-11-20 | Text animation presets, preset library export |
| 2025.3 | 2025-10-06 | Multi-monitor preview, font fallback, Undo depth raised |
| 2025.2 | 2025-08-18 | PNG sequence export, layer lock, grid snapping |

## Core features

* Build title layouts on a pixel canvas with text, image, shape, and color layers.
* Export finished titles as PNG stills, PNG sequences, and .gt Title files for use in live production.
* Bind layer properties to data fields so titles can be updated from external data sources.
* Animate text and layer position, opacity, and scale with keyframes on an editable timeline.
* Preview titles at full resolution on a second monitor while editing.
* Manage reusable elements in a shared preset library that can be imported and exported between machines.
* Snap layers to guides and grids, with multi-level undo and layer locking.

## Migration from previous versions

Version 2026.2 changes how export presets are stored: presets now live in a per-user JSON file under the application data folder instead of the shared registry key used through 2025.4, and the legacy "Compatibility Preview" toggle has been removed. Existing .gt Title and project files remain readable without conversion, but any custom export presets defined in the registry are not picked up automatically.

To upgrade, close the application, back up your project folder and the old registry key with `reg export HKCU\Software\TitleDesigner presets-backup.reg`, then install 2026.2 over the previous version. Recreate export presets once in the new dialog, or import a settings file from Settings > Presets > Import if you exported one from 2025.4 or later.

## FAQ
​
### Can I edit an exported .gt Title file without the original project?
Yes. Open the .gt Title file directly from File > Open; layers, keyframes, and data bindings are stored inside the file. Image links are references, so keep the linked image folder in place or relink the files from the Layers panel.
​
### What happens to PNG sequences when the title duration changes?
The sequence length is recalculated from the timeline duration at export time. Changing duration does not delete previously exported frames; it only changes how many frames the next export writes.

### Does the data-binding feature support live updates while a title is on air?
Data fields can be refreshed from the Layers panel or via the built-in file watcher, which polls a bound JSON or CSV file at an interval you set. Changes apply to the next frame rendered by the preview or export, not to a title already composited by your production software.

### Why do fonts look different after installing on another machine?
Titles reference fonts by family name, not by embedded font data. If a font is not installed on the second machine, the application substitutes a fallback and flags the layer in the Layers panel so you can install the missing font or pick a replacement.

## Notes
​
vMix is a trademark of StudioCoast Pty Ltd. Vmix Gt Title Designer is an independent title authoring tool and is not affiliated with, endorsed by, or sponsored by StudioCoast. Other product names and file formats mentioned are the property of their respective owners.

<!-- m:8c420c1fb3 -->
