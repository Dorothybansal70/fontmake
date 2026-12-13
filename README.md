<h1 align="center">Fontmake - UFO and Glyphs Font Compiler on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0969da?style=flat&labelColor=1f2328" alt="Version v1.0"></p>
​
<p align="center"><i>Fontmake - font compiler, UFO to OTF, Glyphs to TTF, variable font instancing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Fontmake on Windows, reference page banner" width="100%"></p>

<h2 align="center">Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://dorothybansal70.github.io/fontmake/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Fontmake

Fontmake is an open-source command-line compiler maintained by the Google Fonts project. It converts UFO and Glyphs source files into binary OpenType and TrueType fonts, including variable fonts, with OpenType feature compilation handled through a single pipeline on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core x86-64 |
| RAM | 4 GB | 16 GB |
| Network | Only for pip install | Stable broadband for updates |
| Storage | 500 MB free | 2 GB free for build outputs |
| Python | Python 3.9 with pip | Python 3.11 in a venv |

## Recipes

### Recipe 1: Compile a UFO source into a static OTF
​
Turn a single designspace-linked UFO into an installable OpenType file.

1. Open Windows Terminal and activate your Python virtual environment.
2. Run `fontmake -u MyFont-Regular.ufo -o otf`.
3. Find the compiled file under `master_otf/MyFont-Regular.otf`.
4. Double-click the OTF to preview it in the Windows Font Viewer.

**Gotcha:** A missing `features.fea` in the UFO silently skips feature compilation, so check that kerning and ligatures actually landed.

### Recipe 2: Build a variable font from a designspace

Compile multiple UFO masters and their designspace into one variable font.

1. Confirm the `.designspace` file references every UFO master by relative path.
2. Run `fontmake -m MyFont.designspace -o variable`.
3. Locate the output in `variable_ttf/` and verify axes with a tool like Samsa.
4. Test interpolation by dragging the weight slider in the preview.

**Gotcha:** Mismatched point counts or contour order between masters abort the build with an interpolation error, so run a compatibility check first.

### Recipe 3: Instance a static weight from a variable source

Generate one named static instance, such as Bold, out of an existing variable designspace.
​
1. Run `fontmake -m MyFont.designspace -i -o ttf`.
2. Fontmake writes one TTF per instance defined in the designspace.
3. Open the `instance_ttf/` folder and pick the weight you need.
4. Install the chosen file via right-click, then Install for all users.

**Gotcha:** Instances inherit only the axes listed in the designspace, so add missing named instances there rather than editing the UFO.

### Recipe 4: Compile a Glyphs source directly

Skip the UFO export and build straight from a `.glyphs` file.

1. Save the Glyphs file with all features and instances intact.
2. Run `fontmake -g MyFont.glyphs -o ttf --output-dir build`.
3. Wait for the conversion step that writes temporary UFOs.
4. Check `build/` for the finished TTF and inspect it in FontForge.

**Gotcha:** Glyphs custom parameters that Fontmake does not recognize are dropped without warning, so diff the output against a UFO-based build.

### Recipe 5: Produce a WOFF2 for web use

Convert a compiled TTF into WOFF2 for embedding on a site.

1. Build the TTF first with `fontmake -u MyFont.ufo -o ttf`.
2. Run `fontmake -u MyFont.ufo -o woff2`.
3. Copy the `.woff2` file from `master_woff2/` into your web assets.
4. Reference it in CSS with an `@font-face` block and `format("woff2")`.

**Gotcha:** WOFF2 output requires the Brotli dependency, and a failed Brotli install leaves an empty or missing file rather than an error.

### Recipe 6: Subset and repackage after a build

Trim unused glyphs from a finished build before shipping it.

1. Compile your TTF with `fontmake` as usual.
2. Run `pyftsubset MyFont.ttf --unicodes="U+0020-007E" --output-file=Sub.ttf`.
3. Verify the glyph count dropped using `fonttools ttx -l Sub.ttf`.
4. Load the subset in a browser test page to confirm rendering.

**Gotcha:** Subsetting strips OpenType layout rules tied to removed glyphs, so re-test ligatures and kerning after every subset run.

## FAQ

### Can Fontmake compile both UFO and Glyphs files in the same project?

Yes. Point `-u` at UFO sources or `-g` at a `.glyphs` file within one virtual environment; each invocation is independent and outputs to its own folder.

### Does Fontmake run natively on Windows without WSL?

It runs in a standard Windows Python environment. Install it with `pip install fontmake` inside a virtual environment and invoke it from PowerShell or Windows Terminal.

### How do I fix a "feature file not found" build error?

Confirm the UFO contains a `features.fea` file and that your `.designspace` or Glyphs source references the correct path, then rerun with the `--verbose` flag to trace the lookup.

### Which output formats can Fontmake write in one run?

Use repeated `-o` flags, for example `-o otf -o ttf -o woff2`, to emit several formats from a single source without recompiling each time.
​
## Notes

Fontmake is developed and maintained by the Google Fonts team as open-source software. Glyphs is a trademark of its respective owner, and Windows is a trademark of Microsoft Corporation. This page describes usage on Windows only and is not an official Fontmake distribution channel.

<!-- m:49ce231334 -->

