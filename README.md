<h1 align="center">Vray 6 Maya - Rendering Plugin for Autodesk Maya on Windows 10/11</h1>

<p align="center"><i>V-Ray 6 for Maya is a rendering plugin from Chaos that adds production-grade CPU and GPU rendering to Autodesk Maya. It is used by 3D artists, lighting specialists, and animation studios who need predictable, repeatable output from complex scenes. Whether you are lighting a single product shot or rendering an animated sequence, it slots into the Maya workflow you already know.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ea580c?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Vray 6 Maya on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://beverly-ramos.github.io/vray-6-maya/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vray 6 Maya

V-Ray 6 for Maya is a rendering plugin, made by Chaos, that replaces or supplements Maya's built-in renderers with a physically based engine that runs on both CPU and GPU. What sets it apart from stock Maya rendering is the combination of a live frame buffer with light mixing, integrated denoising, and proxy mesh support, so heavy scenes stay workable from look development through final output.

It was built for the day to day reality of Maya production on Windows: scenes with many lights, dense geometry, and iterated look development. It installs alongside your existing Maya version, appears as a renderer option in the Render Settings window, and reads and writes the same project files your team already shares, so it fits into a pipeline rather than replacing it.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (version 1909 or later) | Windows 11 64-bit |
| CPU | Intel or AMD 64-bit processor with SSE4.2 | 8 cores or more for CPU rendering |
| RAM | 8 GB | 32 GB or more for complex scenes |
| GPU | Not required for CPU rendering | NVIDIA or AMD GPU with current drivers for GPU rendering |
| Storage | 10 GB free for installation and cache | SSD with extra space for scene assets and proxy files |
| Maya | Autodesk Maya 2022 or newer | Matching Maya version with the latest update installed |

## What It Does

* Renders Maya scenes on the CPU or the GPU from a single set of settings in the Render Settings window.
* Displays rendered frames in the V-Ray Frame Buffer, where you can compare renders and adjust exposure and color without leaving the window.
* Mixs lights interactively in the Frame Buffer, letting you relight a scene after the render finishes.
* Denoises rendered images on the fly, removing noise from low-sample renders while you refine lighting.
* Loads heavy geometry as V-Ray proxy meshes, so dense assets stream from disk instead of consuming all available memory.
* Bakes lighting and surface data into textures for faster re-rendering of static elements.
* Exports and imports materials through the V-Ray material node set inside Maya's Hypershade.

## Why It's Useful

When a scene grows past a few million polygons, Maya's viewport and stock renderer start to struggle. V-Ray proxy meshes let you keep that geometry in the scene without loading it all at once, which means a tree library or a detailed set piece does not bring the whole session to a halt.

Lighting iteration is where most time disappears on a project. The Frame Buffer's light mixing means you can render once, then brighten a fill light or dim a practical without re-rendering the whole frame. Combined with on-the-fly denoising, you get a usable preview in a fraction of the time, which changes how many looks you can try in a day.

GPU rendering matters when a deadline is close and the CPU farm is busy. Switching the engine to GPU in the same settings panel lets a single workstation produce frames that would otherwise queue behind other jobs, and the output matches what the CPU path produces, so you are not maintaining two separate lighting setups.

## Getting Started

1. Download the V-Ray 6 for Maya installer from the Chaos website and run it, then select the Maya versions you want it installed into.
2. Launch Maya and open the Render Settings window, then set the Render Using dropdown to V-Ray.
3. Switch to the V-Ray tab and choose CPU or GPU as the rendering engine, depending on your hardware.
4. Open the V-Ray Frame Buffer from the V-Ray menu and render a single frame with the Render button to confirm the plugin is working.
5. Set the output path and resolution in the Common tab of Render Settings before starting a final sequence.

## Common Tasks

**Render a still frame for review.** Open Render Settings, set Render Using to V-Ray, and pick your engine. Press Render and the image appears in the V-Ray Frame Buffer, where you can save it as PNG or EXR from the File menu.

**Lighten or darken a light after rendering.** In the V-Ray Frame Buffer, open the Light Mix panel and adjust the sliders for each light group. The changes apply to the displayed render without re-rendering the scene.

**Replace heavy geometry with a proxy.** Select the mesh in the viewport, then use V-Ray > Create Proxy Mesh from the menu. Point the proxy at the exported file and the original mesh can be hidden or removed.

**Denoise a noisy preview.** In the V-Ray tab of Render Settings, enable the denoiser under the Image Filter section. Render at a lower sample count and the Frame Buffer shows a cleaned image for quick look checks.

## FAQ

### Can I use V-Ray 6 for Maya alongside a different Maya version on the same machine?

Yes. The installer lets you choose which Maya versions to target, and each version gets its own plugin installation. You can keep V-Ray 6 active in one Maya version while leaving another untouched.

### Does GPU rendering produce the same image as CPU rendering?

The GPU engine is built to match the CPU output for the same scene and settings, with a small number of features that remain CPU-only. For most lighting and material work the results are interchangeable, and the engine dropdown in Render Settings is the only thing you change.

### How do V-Ray proxy meshes affect scene memory?

Proxy meshes keep the full geometry on disk and load only what is needed for the current render. This means memory use stays roughly flat as you add more proxy assets, which is the main reason large environment and scattering scenes remain renderable on a workstation.

### What is the V-Ray Frame Buffer used for beyond viewing renders?

It is the main workspace for reviewing and adjusting output. You can compare two renders side by side, change exposure and white balance, mix lights, and save the result in common image formats, all without returning to Maya's render settings.

## Notes

V-Ray is a trademark of Chaos Software. Autodesk and Maya are trademarks of Autodesk, Inc. This page describes V-Ray 6 for Maya on Windows and is not affiliated with or endorsed by Chaos or Autodesk.