[Castellano](CHANGELOG.md) · [Català](CHANGELOG_ca.md) · **English**

# 📝 Changelog

All notable changes to **Conversor PDF a EPUB** (**pdf->epub**) are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-09

First public version: converts PDF to EPUB 3 offline on Windows, Linux and Android.

### 📚 Conversion

- Converts one PDF, several or a folder (with or without subfolders) without asking anything. The EPUB is saved next to the PDF with its name (`My book.pdf` → `My book.epub`) and, if it already exists, it is left alone, replaced or saved as `My book (2).epub`, as you choose.
- Reads PDFs with [PDFium](https://pdfium.googlesource.com/pdfium/): text with its size, bold and italics, images, bookmarks and metadata.
- **EPUB 3** with a nested navigable table of contents (`nav.xhtml`), `toc.ncx` for older readers, landmarks, a cover marked as such, a *page-list* with the original pages, and metadata for title, author, language and accessibility. The EPUBs in the tests pass [EPUBCheck](https://github.com/w3c/epubcheck) 5.4.0 with no errors or warnings.
- **Book layout:** paragraphs that flow across pages too, words split by a hyphen joined back, headers, footers and page numbers removed, italics and bold, headings by font size, parts and chapters, printed contents pages with every entry linked, glossaries that do not turn into chapters, scene breaks and centred text.
- **Chapters and contents** from the PDF bookmarks (with all their levels), from the headings it detects or, if there are neither, from runs of pages. Each chapter starts on a new page and large ones are split into files of about 100 KB.
- **Pop-up footnotes** (or ordinary links, if you prefer).
- **Images** in place and with their orientation, in four quality levels; without them, a text-only EPUB. **Tables and vector drawings** go in as images so they do not fall apart, with their text as alternative text.
- **Fixed layout** (pages as images) for comics, magazines and maps, by hand or automatically when the PDF has almost no text.
- **Two text styles:** classic (justified, with indent) and modern (separated paragraphs, no indent).
- **Books in Spanish, Catalan and English:** the language is detected (or set) and decides the hyphenation rules —in Catalan, the geminated l as well— and the texts the app adds to the EPUB (Contents, Cover, Page…), which are in the language of the book.
- Converting **never uses the network**. The EPUB is written to `<name>.epub.part` and renamed when finished; the PDF is not modified. Cancel stops at once and leaves no half-written files.
- The same PDF always gives the same content and the same identifier.

### 🔤 OCR

- Recognition of scanned pages offline, with the [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny models on [ONNX Runtime](https://github.com/microsoft/onnxruntime). The engine and the models are only loaded if there are scanned pages.
- Automatic mode tells a scanned book (OCR, into reflowable text) from a comic or a map (pages as images). In a PDF with text, loose scanned pages go through the OCR; plates, photos and drawings stay as images.
- Three options: OCR only on pages without text, never, or always (for PDFs whose text is broken).
- Fixes for what the models cannot read: the opening `¡` in Spanish and the Catalan geminated l (`l·l`). It recognises chapters, parts, bold headings (by stroke thickness), paragraphs and Roman chapter numbers.
- Several engines work at once depending on the computer's cores. In the tests, the character error rate was 0.08 % on a Spanish book and 0.61 % on a Catalan one.
- If the OCR confidence is low, the summary flags the book as “OCR, please check”.

### 🖥️ Windows and Linux app

- Interface built with [Slint](https://github.com/slint-ui/slint) in the Windows 11 (Fluent) style, in light or dark theme. Home, Converting and Summary screens.
- Drag and drop, “Choose PDF…” and “Choose folder…”, a file queue, progress per file with its phase and a total, Cancel, and a summary with cards by status that filter the list. A single window: what arrives while converting is added to the queue.
- Settings that are saved instantly (see *Settings* in the [README](README_en.md#-settings)) and never ask anything during a conversion.
- Interface in **Spanish, Catalan and English**, with keyboard shortcuts, screen reader support and hover tooltips. The text size follows the system's or can be set between 80 and 225 %.
- **Context menu** and **“Open with”**: on Windows, on PDFs and on folders, folder backgrounds and drives (with “This folder only” and “Including subfolders”), without administrator rights; on Linux, the applications-menu launcher and the menus of [Nautilus](https://gitlab.gnome.org/GNOME/nautilus), [Nemo](https://github.com/linuxmint/nemo) and [Dolphin](https://invent.kde.org/system/dolphin).
- **Background mode:** an icon next to the clock with the progress, a system notice when it finishes, and automatic exit after 30 seconds if the window is not opened.
- The **`pdf-epub`** terminal command with the same conversion options, for scripts and tests (`--simulacion` says what it would do without writing anything).

### 🤖 Android app

- The same interface in the Material style, for Android 9 or later (arm64).
- **“Open with” and “Share”** with “pdf->epub”, one or several PDFs. The conversion runs in a foreground service, with a progress notification and “Cancel”, and the final notification opens the EPUB.
- Saves the EPUB next to the PDF with the “All files access” permission (the app asks for it, with an explanation) and, without it, in `Download/pdf-epub/`.
- System pickers to choose PDFs and folders, background mode, a power button, respect for the safe area and for the system font size, and “Open folder” with your file manager.

### 🔄 Updates

- The app looks for new versions on startup, at most once a day (it can be turned off), and with “Check now”. It sends nothing of yours.
- “Update” downloads the file and only installs it if **its SHA-256 checksum and its [minisign](https://github.com/jedisct1/minisign) signature match** (with the public key built into the app) and the signed comment names that very file. Otherwise it deletes it and warns you.
- Each system updates in its own way: the Windows installer silently, the `.deb` and `.rpm` with the package manager (asking for the password through [polkit](https://github.com/polkit-org/polkit)), the [AppImage](https://github.com/AppImage/appimagetool) by replacing the file, and Android with the system installer. If a conversion is running, it waits for it to finish. When the new version opens, it says “Updated to version X”.

### 📦 Packages and publishing

- **Windows:** an [Inno Setup](https://github.com/jrsoftware/issrc) per-user installer (no administrator) in Spanish, Catalan and English, which updates over the existing install, does not let you go back to an older version without asking and removes the context menu on uninstall; and a portable `.zip`.
- **Linux:** `.deb` and `.rpm` (with [nfpm](https://github.com/goreleaser/nfpm)), an [AppImage](https://github.com/AppImage/appimagetool) that does not need `libfuse2`, and a `.tar.gz`, built on AlmaLinux 9 to work on any distribution with glibc 2.34 or later.
- **Android:** an arm64 APK signed with the app's key.
- A GitHub Actions workflow builds and tests every package (Windows Server 2022 and 2025, ten Linux distributions and an Android 15 emulator) before publishing.
- Each Release includes `SHA256SUMS.txt`, a [minisign](https://github.com/jedisct1/minisign) signature for every file, the build provenance attestation and the `INSTALAR-<version>` instructions in Spanish, Catalan and English.

### 🔒 Security

- Converting does not use the network; the PDF is treated as untrusted input ([PDFium](https://pdfium.googlesource.com/pdfium/) without JavaScript or XFA, text escaped as XML) and is never modified. Details are in [SECURITY_en.md](SECURITY_en.md).
- The signing keys are not in the repository.

### 📖 Documentation

- README, security policy, changelog and technical notes, each in Spanish, Catalan and English.

[1.0.0]: https://github.com/danimagan/pdf-epub/releases/tag/v1.0.0
