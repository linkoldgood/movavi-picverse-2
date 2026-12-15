<h1 align="center">Movavi Picverse 2 - Photo Editing and RAW Workflow Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Movavi Picverse 2 - photo editor, RAW support, AI object removal, layer adjustments, batch export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Movavi Picverse 2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://linkoldgood.github.io/movavi-picverse-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added AI object removal for selections across RAW and TIFF files, with mask refinement in the Remove Object panel.
* Improved batch export throughput by roughly 30 percent when processing 200 or more images to JPEG and PNG simultaneously.
* Fixed a crash in the Layers panel when reordering more than 40 adjustment layers on high-resolution RAW files.
* Added import of Canon CR3 and Sony A7 IV ARW profiles, with lens corrections applied automatically on load.
* Removed the legacy 32-bit plugin bridge and dropped support for 16-bit PSD exports older than Photoshop CS6.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | AI object removal refinements, CR3 and ARW profiles, faster batch export |
| 2026.1.2 | 2026-01-19 | Layers panel reorder fix, color profile import, histogram accuracy |
| 2025.4 | 2025-11-27 | Non-destructive adjustment stack, TIFF 16-bit output, mask feathering |
| 2025.3.1 | 2025-09-08 | RAW decoding fixes, batch rename rules, XMP sidecar read speed |
| 2025.2 | 2025-06-16 | Redesigned Export dialog, presets sync, GPU acceleration toggle |

## Core features

* Supports RAW decoding for CR2, CR3, NEF, ARW, RAF, DNG and ORF files, with per-camera color profiles.
* Applies AI object removal to selected areas and refines masks with a brush before rendering.
* Keeps layer adjustments non-destructive, including curves, levels, hue and local sharpen.
* Exports batches to JPEG, PNG, TIFF 8-bit and 16-bit, and PDF with resizable output presets.
* Organizes catalogs in a project folder with sidecar XMP metadata written alongside originals.
* Runs GPU-accelerated previews for adjustments and filters, with a toggle in Preferences.
* Includes healing brush, clone tool, straighten, crop presets and perspective correction.
* Reads and writes XMP metadata so edits round-trip with Lightroom and Bridge catalogs.

## Migration from previous versions

Picverse 2 uses a new catalog format, so projects saved in version 1.x open in read-only mode until they are converted. Adjustments from the older stack are mapped to the new non-destructive layer system, and a few legacy filters, including the old Film Grain variant, are no longer available. Presets stored in `Documents\Movavi\Picverse\Presets` are copied automatically, but custom masks on layered PSD projects need to be rebuilt after conversion.

Before upgrading, close any open catalog and back up the `Documents\Movavi\Picverse` folder, including the `Catalogs` and `Presets` subfolders. Run the installer, then open Picverse 2 and choose File > Import Previous Settings to pull over presets, export templates and Preferences. The old version stays installed alongside until you remove it from Apps & features, so converted projects can be compared before cleanup.

## FAQ

### Can Picverse 2 open catalogs created in Picverse 1.x?

Yes. Open the catalog from File > Open Catalog and confirm conversion. The original file is left untouched, and a converted copy is written with a `.pv2catalog` extension.
​
### Does the AI object removal work on layered projects?

It runs on the active layer, so stack a duplicate above the original if you want to keep the untouched pixels. The mask refinement controls stay editable in the Remove Object panel until export.

### Which RAW formats get automatic lens correction?

Canon CR3, Sony ARW and Nikon NEF profiles ship with lens correction data. Other formats load correctly but need manual correction from the Adjust panel unless an XMP lens profile is present.

### Can batch export keep folder structure from the source directory?
​
Yes. In the Export dialog, enable Preserve Subfolders and the output mirrors the source tree. Rename rules can add date, sequence number or camera model tokens to file names.

## Notes

Movavi Picverse is a product of Movavi Software. Windows, Photoshop and Lightroom are trademarks of their respective owners. RAW format names belong to their camera manufacturers. Export capabilities and catalog behavior may vary by camera model and file version.

<!-- m:f2c58d4c9b -->
