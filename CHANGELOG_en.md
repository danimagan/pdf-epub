[Castellano](CHANGELOG.md) · [Català](CHANGELOG_ca.md) · **English**

# 📝 Changelog

The changes in each version of **Conversor PDF a EPUB** (**pdf->epub**). The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/).

## [1.0.1] - 2026-12-10

### 🔄 Changed

- **Language:** the Windows installer no longer asks for the language: it uses the Windows one (Spanish, Catalan or English; any other, English). The app follows the system with the same rule on Windows, Linux and Android: with a language that is none of the three, it now shows in English (before, in Spanish). The app language is only changed in *Settings › Application › Language*.
- **Windows:** when installing or reinstalling (also over a previous version), the app goes back to the system language, even if another one had been chosen in Settings. When it updates itself from within the app, it keeps the chosen language.

### ✨ Added

- **Windows and Linux:** the `Page Up` and `Page Down` keys scroll long screens by one page (Settings, About and the Converting and summary lists), as well as the mouse wheel and the scroll bar.

### 🐛 Fixed

- **Linux:** dragging and dropping files and folders onto the window also works on [Wayland](https://gitlab.freedesktop.org/wayland/wayland), the default session of GNOME and KDE Plasma on Ubuntu, Fedora, AlmaLinux, Debian… Before, it only worked on [X11](https://gitlab.freedesktop.org/xorg/lib/libx11). It applies to every Linux package (`.deb`, `.rpm`, [AppImage](https://github.com/AppImage/AppImageSpec) and `.tar.gz`).
- **Windows:** on the last page of the installer, the “Finish” button sits in the bottom right corner (before, it was shifted, with a gap on its right).

## [1.0.0] - 2026-12-09

First public version: converts PDF to EPUB 3 offline on Windows, Linux and Android.

### ✨ Added

- **Conversion without questions and without network:** one PDF, several or a folder (with or without subfolders). The EPUB is saved next to the PDF with its name; if it already exists, it is kept, replaced, or `Book (2).epub` is created. The PDF is never modified and cancelling leaves no half-written files.
- **EPUB 3** with cover, navigable table of contents, chapters, paragraphs that flow across pages, italics and bold, images, pop-up footnotes and the original page numbers; without headers, footers or page numbers. The EPUBs from the tests pass [EPUBCheck](https://github.com/w3c/epubcheck) with no errors or warnings.
- **Offline OCR** of scanned pages, with the [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny models from [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) on [ONNX Runtime](https://github.com/microsoft/onnxruntime). If it is unsure, the summary marks the book as “OCR, please check”.
- **Pages as images** for comics, magazines and maps, by hand or automatically.
- **Books in Spanish, Catalan and English:** the language decides hyphenation (in Catalan, also the *ela geminada*) and the text added to the EPUB.
- **App** with [Slint](https://github.com/slint-ui/slint) in Spanish, Catalan and English, with light or dark theme: drag and drop, queue, progress, Cancel and summary with cards; context menu and “Open with” on Windows and Linux; “Open with” and “Share” on Android; background mode; and the `pdf-epub` terminal command.
- **Updates:** the app checks for new versions at most once a day and only installs one if its SHA-256 checksum and its [minisign](https://github.com/jedisct1/minisign) signature match.
- **Packages:** Windows installer ([Inno Setup](https://github.com/jrsoftware/issrc), no administrator) and portable `.zip`; `.deb`, `.rpm`, [AppImage](https://github.com/AppImage/AppImageSpec) and `.tar.gz` for Linux with glibc 2.34+; APK for Android 9+ (arm64). Each Release carries `SHA256SUMS.txt`, a [minisign](https://github.com/jedisct1/minisign) signature for each file and the build provenance attestation.

[1.0.1]: https://github.com/danimagan/pdf-epub/releases/tag/v1.0.1
[1.0.0]: https://github.com/danimagan/pdf-epub/releases/tag/v1.0.0
