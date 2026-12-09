[Castellano](NOTAS-TECNICAS.md) · [Català](NOTAS-TECNICAS_ca.md) · **English**

# 🧩 Technical notes

How **Conversor PDF a EPUB** (**pdf->epub**) works inside: the architecture, what happens from opening a PDF to writing the EPUB, OCR, how each platform is built and tested, the updater, and why the important decisions were made. To use the app, the [README](../README_en.md) is enough; this is for anyone who wants to understand the code or change it. If anything here disagrees with the code, the code wins.

> [!NOTE]
> Module, function and option names in the code are in Spanish, and so are the comments.

## 🧭 Architecture

It is a [Cargo](https://github.com/rust-lang/cargo) workspace in [Rust](https://github.com/rust-lang/rust) (edition 2024) with three crates:

| Crate | What it is | Own dependencies |
|---|---|---|
| `crates/nucleo` | The conversion: PDF → book model → EPUB. **No interface and no network.** It only reports what it does through events | [pdfium-render](https://github.com/ajrcarey/pdfium-render), [image](https://github.com/image-rs/image), [zip](https://github.com/zip-rs/zip2) and, with the `ocr` feature (default), [ort](https://github.com/pykeio/ort) |
| `crates/cli` | The `pdf-epub` command: tests, scripts and debugging | Only `nucleo` |
| `crates/app` | The app with a [Slint](https://github.com/slint-ui/slint) interface, the same on Windows, Linux and Android (on Android it is the `libpdfepub.so` library) | `nucleo`; the updater and the system-specific parts, below |

Because the core knows nothing about the interface, the command, the window, background mode and Android all use exactly the same conversion code. Its contract is three things: `Opciones` (what is requested), `Evento` (`Empieza`, `Pagina`, `Ocr`, `Escribiendo` and `Termina`, for progress) and `Estado` (`Convertido` with its `Detalles`, `YaExistia`, `Simulado` or `Fallo`). Cancelling is an `AtomicBool` that the core checks between pages.

### Core (`crates/nucleo/src`)

| Module | What it does |
|---|---|
| `lib.rs` | `convertir` (one PDF) and `convertir_lote` (files and folders): validates, chooses the mode, calls the rest and writes safely. Also `expandir` (walks folders) and PDF detection by its signature |
| `pdf.rs` | Reading with [PDFium](https://pdfium.googlesource.com/pdfium/): text lines with their style and position, images, vector regions, bookmarks and metadata; page rendering; and handing scanned pages over to OCR |
| `maqueta.rs` | Layout: from loose lines to paragraphs, headings, notes, chapters and table of contents |
| `ocr.rs` | OCR with the [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny models on [ONNX Runtime](https://github.com/microsoft/onnxruntime) |
| `libro.rs` | Intermediate model: chapters, blocks, images, notes, cover and metadata |
| `epub.rs` | Writing the reflowable EPUB 3 |
| `fijo.rs` | Writing the fixed-layout EPUB (each page, one image) |
| `idioma.rs` | Detecting the book's language and the texts added to the EPUB in each language |

### App (`crates/app/src`)

| Module | What it does |
|---|---|
| `escritorio.rs`, `main.rs` | Start-up on Windows and Linux: arguments (`--menu`, `--subcarpetas`, `--sin-subcarpetas`, `--integrar`, `--quitar-integracion`…), window and self-test |
| `android.rs` | Start-up on Android: the [Slint](https://github.com/slint-ui/slint) activity and the calls to [Java](https://github.com/openjdk/jdk) through JNI ([jni](https://github.com/jni-rs/jni-rs)) |
| `comun.rs`, `trabajo.rs` | What the window does the same on all three systems: queue, Cancel, settings and summary. `trabajo.rs` holds the thread that converts the queue with the core and sends notices to the window |
| `instancia.rs` | A single window: a second instance hands its files to the first |
| `bandeja.rs` | Background mode: icon next to the clock and a notice when done |
| `integracion.rs` | Context menu, “Open with” and launcher for each system |
| `paquete.rs` | How the app is installed (installer, portable, `.deb`, `.rpm`, [AppImage](https://github.com/AppImage/appimagetool), `.tar.gz`, APK) |
| `sistema.rs` | Opening files and folders, clipboard, system language, text size and the program that opens EPUB files |
| `ajustes.rs` | Settings in `config.toml` |
| `actualizador.rs`, `actualizaciones.rs` | The updater: the inner part (no interface) and the window part |
| `demo.rs` | Sample data for the screenshots (`--demo`, `--capturas`) |

### Interface (`ui/`), Android and packaging

| Folder | Contents |
|---|---|
| `ui/` | `app.slint` (window and shortcuts), `tema.slint`, `componentes.slint`, `bandeja.slint`, `pantallas/` (Start, Converting, Summary, Settings and About) |
| `ui/estilos/` | The two styles: `fluent/` (Windows and Linux, with the icons from [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons)) and `material/` (Android, with [Material Symbols](https://github.com/google/material-design-icons)). `build.rs` picks the one for each system |
| `ui/traducciones/` | The Spanish, Catalan and English `.po` files ([Slint](https://github.com/slint-ui/slint)'s `@tr()`), maintained with `herramientas/traducciones.py` |
| `ui/icono/` | The app icon (“Book and arrow”): SVG, PNG, `.ico` and the Android resources |
| `android/` | The [Java](https://github.com/openjdk/jdk) layer: `MainActivity`, `ServicioConversion` and `ProveedorArchivos`; the manifest; `construir-apk.sh` and `probar-emulador.sh` |
| `packaging/` | `windows/` ([Inno Setup](https://github.com/jrsoftware/issrc) script, packaging and tests), `linux/` (packaging, AlmaLinux 9 build, tests, `AppRun` and the package scripts) and `instalar/` (the `INSTALAR-<version>` template) |
| `herramientas/` | `recursos.sh`, `validar-epub.sh`, `probar-actualizacion.sh` and its test server, `traducciones.py`, `icono.py`, `iconos.sh` and `pdf-de-prueba.py` |
| `.github/workflows/` | `pruebas.yml` (on every push) and `compilar.yml` (packages, tests of each one and publishing) |

### Cargo features

| Crate | Feature | What for |
|---|---|---|
| `nucleo` | `ocr` (default) | OCR, with `ort`. Without it, `convertir` returns `Error::Ocr` when it is needed |
| `pdf-epub-app` | `actualizador` (default) | Search, download, verify and install versions ([ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls), [sha2](https://github.com/RustCrypto/hashes), [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) and [serde_json](https://github.com/serde-rs/json)) |
| `pdf-epub-app` | `pruebas-actualizacion` | Only to test the updater against a server that imitates GitHub. **Never in published versions** |
| `pdf-epub-app` | `play` | The skeleton of the Google Play variant (no “All files access”, no updater and no internet permission). Not published for now |

## 🔄 How a PDF is converted

1. **Validate.** The `%PDF-` signature is checked in the first 1024 bytes (the extension is not enough). If the `.epub` already exists, depending on the option it is left alone (`YaExistia`), replaced or numbered (`Book (2).epub`). With the simulation, the destination is returned and nothing else is done.
2. **Choose the mode.** `Texto` and `Paginas` are direct. In `Automatico`, characters per page are counted in a sample of up to 40 pages spread across the document: with 50 or more it is a text book. With fewer, three pages (at a quarter, half and three quarters of the document) go through OCR: if they yield at least 600 letters of prose per page on average with a confidence of 0.6 or more, it is a **scanned book** (text with OCR); otherwise, or if OCR is not available, it is a comic, a map or similar and is made with **pages as images**.
3. **Read with [PDFium](https://pdfium.googlesource.com/pdfium/)** (`pdf.rs`):
   - Text is grouped into lines and each line into runs with the same size, bold and italic. The reading order is the one [PDFium](https://pdfium.googlesource.com/pdfium/) gives.
   - Images are not extracted raw: their area of the page is rendered, which respects flips, rotations, masks and transparency. They are rescaled to the chosen maximum side and encoded as JPEG (opaque photos) or PNG (transparency and drawings with few colors).
   - The page's vector paths (charts, diagrams, tables with borders) are grouped into regions that are rendered as an image; the text left inside becomes the alt text.
   - Bookmarks are read with their nesting level; metadata gives the title and author (if they look good: “Microsoft Word…”, “Untitled”, file names… are discarded and the file name is used instead).
   - A page is **scanned** if it has almost no text (fewer than 20 letters) and an image covers at least 40 % of it. Those pages, or all of them with `--ocr-todas`, are rendered and go through OCR (below).
   - The cover is the large image on the first page (if it covers at least 20 % of it) or, failing that, the whole rendered page.
   - Images that repeat on many pages (frames, logos, ornaments) are discarded. If a page is almost entirely a drawing or an image and has little text, it goes whole as an image; the same if its text is rotated or scattered (labels of a figure), because it cannot be read as text.
4. **Lay out** (`maqueta.rs`). These are heuristics on text position and style:
   - The most used font size is the body; larger ones are headings, with their levels.
   - Lines that repeat at the top or bottom of many pages (headers and footers) and page numbers are removed.
   - The right margin of each page is where 90 % of normal text lines end; the left one is where continuation lines start (those that follow a full line, which never open a paragraph). That makes conversion deterministic: it used to come from a `HashMap` with ties.
   - A new paragraph starts with an indent, after a gap, or when the previous line ends short and with a full stop; paragraphs that continue on the next page are also joined.
   - Words split by a hyphen at the end of a line are joined (if what follows starts in lowercase) and, in Catalan, the *ela geminada* (`col-` + `lecció` → `col·lecció`).
   - It detects centered text and verse, scene breaks, part and chapter titles (in all three languages: “Capítulo”, “Capítol”, “Chapter”…), glossaries (ten or more consecutive short titles, in alphabetical order, are bold terms, not chapters) and **printed tables of contents**, which go into their own file with each entry linked to its chapter.
   - **Footnotes:** at the bottom of the page it looks for an area of smaller type that starts with a mark (`3`, `*`, `†`…) that also appears as a superscript in the text, and turns them into calls and notes.
5. **Language.** If it is not fixed, it is detected from a text sample by counting function words of each language (`idioma.rs`). It decides the hyphenation rules and the texts added to the EPUB.
6. **Chapters and table of contents.** They come from the PDF bookmarks, with all their levels; if there are none, from the detected headings; if not, from page ranges. Each chapter starts on a new page and large ones are split into files of about 100 KB, at a split level chosen according to how many entries there are and how much they take.
7. **Write the EPUB** (`epub.rs`): `mimetype` first and uncompressed; `META-INF/container.xml`; in `OEBPS/`, the chapters, `nav.xhtml` (nested table of contents, landmarks and *page-list*), `toc.ncx`, `content.opf` (with title, author, language, date and [schema.org](https://schema.org/) accessibility metadata), the cover, the images and the CSS of one of the two styles. Notes carry `epub:type="noteref"` and `footnote` if pop-up notes are requested. All the XML is written by hand, with escaped text and no control characters. The identifier comes from the PDF's content: the same PDF always gives the same one.
8. **Safe writing.** `<name>.epub.part` is written; if it was not cancelled, it is renamed. If something fails or is cancelled, the `.part` is deleted.

### Fixed layout

With `Paginas` (or in automatic if the PDF has almost no text and is not a scanned book), `fijo.rs` renders each page as a JPEG with a longest side a third larger than that of loose images (in a comic, the speech balloons are readable) and puts it in its XHTML file as an SVG at 100 % of the screen, which fits. The EPUB is `pre-paginated` and carries the PDF bookmarks as its table of contents.

## 🔤 OCR

- **Models.** The official PaddlePaddle [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny models in [ONNX](https://github.com/onnx/onnx) format ([detection](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_det_onnx) and [recognition](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_onnx)), about 6 MB, plus the `dict.txt` dictionary. They recognize 50 languages, but the app restricts characters to those of Spanish, Catalan and English (ASCII, Latin-1, Latin Extended-A and general punctuation): without that, a stray line is read as a Chinese ideogram.
- **Engine.** The official [ONNX Runtime](https://github.com/microsoft/onnxruntime) from Microsoft, loaded at run time with `ort` in `load-dynamic` mode from the `ocr/` folder next to the executable (or the one given by `--ocr`, or the `PDF_EPUB_OCR` variable). **It is only loaded the first time a scanned page is needed**: with no scanned pages, the library is not even opened and the models are not read. Without the `ocr/` folder, text PDFs work the same and scanned ones go as fixed pages.
- **Detection** (DB): the page is rendered at 1200 px wide (1920 if landscape: two scanned pages together) and turned into a probability map; its blobs are the lines, which are widened as [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) does and merged if they share a line.
- **Recognition** (CTC): each line is cropped to 48 px high and read in batches of 12 of similar width. Each line carries its confidence and the mean stroke thickness, used to tell bold headings apart.
- **After OCR** (`pdf.rs`, `maqueta.rs`): the boxes are turned into lines like those from the PDF, with the font size calibrated and evened out so it does not look like it changes on every line; chapter Roman numerals are fixed (`I` and `1` are easily confused), along with what the models cannot read: the opening `¡` in Spanish (the sentence ends in `!` and does not start with `¡`) and the Catalan *ela geminada* (`l-l` or `l.l` between letters → `l·l`). The illustration on a scanned page is cropped separately.
- **Parallelism.** [PDFium](https://pdfium.googlesource.com/pdfium/) is only used from one thread (it renders the pages); other threads read them. There is one OCR engine per four cores (from one to four), with the remaining threads shared among them, because a single engine does not make good use of many cores. Cancelling empties the queue without reading.
- **Confidence.** It is the mean over the pages that went through OCR. Below 0.90, the status is “OCR, please check”.
- **Development measurements** (they vary with the machine): character error of 0.08 % on a whole Spanish book (63 pages) and 0.61 % on a Catalan one (40 pages), comparing the version scanned at 200 dpi with the PDF with text; 0.24 s per page with 32 cores, 0.34 with 8 and 0.55 with 4. Pages with formulas and figures fail a lot: that is why plates and drawings stay as images.

## 📑 PDFium

- The library is looked for in this order: the `--pdfium` folder, the `PDF_EPUB_PDFIUM` variable, `lib/` next to the executable, the executable's folder and, finally, the system's. On Android it can only be linked once per process: if the activity is reopened without Android closing the process, the one already loaded is reused.
- The binaries are the [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) builds of the official [PDFium](https://pdfium.googlesource.com/pdfium/) code (version `chromium/8193`): without [V8](https://github.com/v8/v8) or XFA, for Windows x64, Linux x64 and Android arm64 and x64 (the latter for the emulator). They are downloaded with `herramientas/recursos.sh` with their SHA-256 pinned.
- [PDFium](https://pdfium.googlesource.com/pdfium/) does not support several threads at once: reading a PDF is sequential and only OCR, images and compression run in parallel. On Windows it uses the system fonts that the PDF does not embed, so some image drawings (not the text) may differ between Windows and Linux.

## 🔨 How each platform is built

### External resources (`herramientas/recursos.sh`)

`herramientas/recursos.sh [linux-x64|win-x64|android-arm64|android-x64]` downloads from their official sources what the app carries inside and checks the SHA-256 of each file, pinned in the script (if it does not match, it deletes the file and fails). None of this goes into the repository. It leaves in `recursos/<platform>/`:

| What | From where | Pinned version |
|---|---|---|
| [PDFium](https://pdfium.googlesource.com/pdfium/) | The [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) builds | `chromium/8193` |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | The official Microsoft package published on [NuGet](https://github.com/NuGet/NuGet.Client) (for Android, the AAR inside it) | 1.32.0 |
| OCR models ([PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR)) | The official PaddlePaddle [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny models | `det.onnx` and `rec.onnx` |
| OCR dictionary | `recursos/ocr/dict.txt`, which is in the repository | — |

With `PDF_EPUB_COPIAR=1` it also copies them to `target/release/` for development. [EPUBCheck](https://github.com/w3c/epubcheck) (5.4.0) is downloaded by `herramientas/validar-epub.sh`, also with its checksum pinned.

### Windows

- It is built on GitHub Actions with `cargo build --locked --release -p pdf-epub-app -p pdf-epub` on Windows Server 2025. `build.rs` writes the resource file with the icon by hand (no `rc.exe` and no extra dependencies) and the app starts without a console window.
- `packaging/windows/empaquetar.ps1` gathers the app, the command, `pdfium.dll`, the `ocr/` folder and the license, writes the `instalacion` file (`portable` or `instalador`) and produces the `.zip` and the installer with [Inno Setup](https://github.com/jrsoftware/issrc) (`instalador.iss`).
- The installer is per-user (`PrivilegesRequired=lowest`, in `%LOCALAPPDATA%\Programs\pdf-epub`), in Spanish, Catalan and English (the chosen language is also the app's: it is passed to `pdf-epub-app --integrar <language>`). The app creates the `pdf-epub-app` *mutex* while it runs: [Inno Setup](https://github.com/jrsoftware/issrc) checks it (`AppMutex`) to ask for the app to be closed and, when updating from the app, to wait for it to finish. It asks before installing a version older than the installed one.
- To test locally from WSL it can be built with [cargo-xwin](https://github.com/rust-cross/cargo-xwin) (only in `clang-cl` mode): `AR_x86_64_pc_windows_msvc=llvm-ar-21 cargo xwin build …`, because `ring` needs `llvm-ar`. Published versions are always built on Windows, on GitHub Actions.

### Linux

- `packaging/linux/compilar-almalinux.sh` builds inside AlmaLinux 9 (glibc 2.34, the minimum supported), with the [Rust](https://github.com/rust-lang/rust) version from `RUST_VERSION` (1.100.1 in CI), and calls `packaging/linux/empaquetar.sh`. Built on a system with a newer glibc, the package would only work on that one and later ones.
- `empaquetar.sh` prepares the folder with the app, `libpdfium.so` and `ocr/` and produces from it:
  - The `.deb` and the `.rpm` with [nfpm](https://github.com/goreleaser/nfpm) (version pinned and checked with its SHA-256). They install in `/usr/lib/pdf-epub` with links in `/usr/bin`, the launcher and the icons, and declare as dependencies the system libraries the window needs. When fully uninstalled, a script removes from each user the context menu the app put there.
  - The [AppImage](https://github.com/AppImage/appimagetool), without `appimagetool`: a `squashfs` image (from [squashfs-tools](https://github.com/plougher/squashfs-tools), compressed with [zstd](https://github.com/facebook/zstd)) glued to the [type2-runtime](https://github.com/AppImage/type2-runtime) start-up stub, pinned by its checksum. That stub does not need `libfuse2`. `AppRun` opens the app or, if the first argument is `pdf-epub`, the command.
  - The `.tar.gz`, with the `instalacion` file set to `tar.gz`.
- Each package carries the `instalacion` file (`deb`, `rpm` or `tar.gz`) next to the executable; the [AppImage](https://github.com/AppImage/appimagetool) is recognized by `$APPIMAGE`.

### Android

- `android/construir-apk.sh [--variante github|play] [arm64-v8a|x86_64]` builds the APK **without [Gradle](https://github.com/gradle/gradle) or [AndroidX](https://github.com/androidx/androidx)**, with the Android SDK and [NDK](https://github.com/android/ndk) tools:
  1. `cargo ndk` ([cargo-ndk](https://github.com/bbqsrc/cargo-ndk), 4.1.2) builds `libpdfepub.so` with the `android` profile (`opt-level = "s"`, to make it smaller) and `libpdfium.so` and `libonnxruntime.so` are added.
  2. `aapt2` compiles the resources (the adaptive icon and the notification one) and links the manifest, which carries the version (`versionCode` = major·10000 + minor·100 + patch). Minimum Android 9 (SDK 28), target Android 16 (SDK 36).
  3. `javac` compiles the three [Java](https://github.com/openjdk/jdk) classes and `d8` turns them into `classes.dex`; a small [Python](https://github.com/python/cpython) script adds them to the APK along with the libraries, **uncompressed** (`extractNativeLibs="false"`), so they are loaded straight from the APK.
  4. `zipalign -P 16` aligns to 16 KB (required by Android 15 and later) and [apksigner](https://android.googlesource.com/platform/tools/apksig) signs with the app's key (`PDF_EPUB_KEYSTORE` and its password, outside the repository) or, only for testing, with the debug one, and warns about it.
- The OCR models go in the *assets* and the activity copies them to the app's folder the first time. The arm64 APK is about 64 MB: [ONNX Runtime](https://github.com/microsoft/onnxruntime) takes about 36 MB uncompressed.
- The [Java](https://github.com/openjdk/jdk) layer is very small: `MainActivity` (the [Slint](https://github.com/slint-ui/slint) activity: file and folder pickers, the “All files access” permission, opening EPUB files and the clipboard), `ServicioConversion` (a foreground service with the progress notification and “Cancel”) and `ProveedorArchivos` (gives another app, the reader, a `content://` address for an EPUB, read-only). **[Java](https://github.com/openjdk/jdk) never calls [Rust](https://github.com/rust-lang/rust):** it stores what arrives (the PDFs from “Open with” or “Share”, what was chosen, the notification's “Cancel”) and a [Rust](https://github.com/rust-lang/rust) timer collects it every 300 ms. [Rust](https://github.com/rust-lang/rust) does call [Java](https://github.com/openjdk/jdk) through JNI.
- The `play` variant removes from the manifest the lines marked `VARIANTE-GITHUB` (the all-files permission, internet and package installation) and is built without the updater. It is only the skeleton: for now only the GitHub variant is published.

### Continuous integration (`.github/workflows/`)

| Workflow | When | What it does |
|---|---|---|
| `pruebas.yml` | On every push and pull request | `cargo clippy` with warnings as errors, `cargo test --workspace`, and converts the two PDFs in `tests/corpus` with the command and validates them with [EPUBCheck](https://github.com/w3c/epubcheck) |
| `compilar.yml` | With a `v*` tag or by hand | Builds and packages Windows, Linux and Android; tests each package; and, if there is a tag, publishes |

`compilar.yml`, in detail: it builds Windows on `windows-2025`, Linux in an AlmaLinux 9 container and Android on Ubuntu with the image's [NDK](https://github.com/android/ndk); it tests each package (see *Tests*); and the `publicar` job checks that the tag matches the version in `Cargo.toml` and that the seven files are there, generates `INSTALAR-<version>` (as `.md` and `.txt`, in the three languages, replacing `{VERSION}` in the template), computes `SHA256SUMS.txt`, makes the provenance attestation with [actions/attest-build-provenance](https://github.com/actions/attest-build-provenance) (only if the repository is public), signs each file with [minisign](https://github.com/jedisct1/minisign) and verifies each signature with the public key the app carries (read from `actualizador.rs`), and creates the Release with the notes from that version's section of `CHANGELOG.md`. While the repository is private, the Release comes out **as a draft**. The secrets it needs are `MINISIGN_SECRET_KEY`, `MINISIGN_PASSWORD`, `ANDROID_KEYSTORE` and `ANDROID_KEYSTORE_PASSWORD`.

## 🧪 Tests

| What | How |
|---|---|
| [Rust](https://github.com/rust-lang/rust) tests | `cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings`, on every push (`pruebas.yml`). They cover layout, language detection, settings, the single instance, system integration and the updater. The interface is tested with [Slint](https://github.com/slint-ui/slint)'s testing backend, which simulates clicks |
| Corpus and [EPUBCheck](https://github.com/w3c/epubcheck) | `tests/corpus` has two public PDFs (*Don Quixote*, one with text and one scanned, for OCR). `pruebas.yml` converts and validates them with [EPUBCheck](https://github.com/w3c/epubcheck) (`herramientas/validar-epub.sh`): no errors or warnings. In development there is also a private corpus of a few dozen PDFs (novels, essays, articles, comics, magazines, scans) that is not published: every layout change is checked against all of them, and the EPUB files are reviewed by hand in a reader such as [Calibre](https://github.com/kovidgoyal/calibre) |
| App self-test | With `PDF_EPUB_AUTOPRUEBA=<folder>`, the app converts what it is given, takes screenshots, saves the summary and closes by itself. This is what the package tests use |
| Windows | `packaging/windows/probar.ps1`, on Windows Server 2022 (the basis of Windows 10) and 2025 (that of Windows 11): installs silently, checks the context menu and “Open with”, converts with the command and with the app, simulates the update as the app does, refuses to install an older version, uninstalls leaving nothing behind and tests the portable one |
| Linux | `packaging/linux/probar.sh`, in containers of Ubuntu 22.04, 24.04 and 26.04, Debian 12 and 13, AlmaLinux 9 and 10, Fedora, openSUSE Tumbleweed and Arch (this one, [AppImage](https://github.com/AppImage/appimagetool) only): installs the package, checks that no library is missing, converts, opens the window (on X11 and Wayland, where the distribution allows it), checks the context menu and uninstalls leaving nothing behind. Locally, `packaging/linux/probar-en-contenedores.sh` does the same with [podman](https://github.com/containers/podman) |
| Android | `android/probar-emulador.sh`, in an Android 15 emulator: installs the APK, grants the permission, opens a PDF with text and a scanned one with “Open with” and waits for their EPUB files |
| Updater | `herramientas/probar-actualizacion.sh linux\|android\|deb\|rpm\|windows [--manipular]`: see *The updater inside* |
| Cancel | The `cancelar` example cancels a conversion after N seconds and measures how long it takes to stop (under 1 s with OCR) |

A version's result is never taken as good until all the package tests pass: `publicar` depends on them.

Development tools in `crates/nucleo/examples/`: `volcar` (the lines of some pages with their size, style and position), `cajas` (page boxes and image matrices), `ocr_lineas` and `ocr_cer` (what OCR reads and its character error rate), `crear_escaneado` (makes a “scanned” PDF from another), `montaje` (image contact sheets) and `cancelar`.

## 🔁 The updater inside

It lives in `crates/app/src/actualizador.rs` (no interface) and `actualizaciones.rs` (window and installation for each system). It is under the `actualizador` feature.

1. **How the app is installed** (`paquete.rs`): the `instalacion` file next to the executable says `instalador`, `portable`, `deb`, `rpm` or `tar.gz`; the [AppImage](https://github.com/AppImage/appimagetool) is recognized by `$APPIMAGE`; Android, by being Android. Without that file (built by hand) it only notifies. From this come the name of the file to download and whether the context menu is on by default.
2. **Search.** On opening, if “Check for updates on start” is on and 24 hours have passed since the last search that got a response, it searches after 3 seconds, without delaying the window (`actualizaciones.txt`, in the settings folder, stores when it searched and which version was open last time). “Check now” always searches and says what it finds. The search is a `GET` to `https://api.github.com/repos/danimagan/pdf-epub/releases/latest` with the agent `pdf-epub/<version>`. A `404` (no Release published) counts as “up to date”; with no connection, nothing is said.
3. **Read the response.** Files whose address does not start with `https://github.com/danimagan/pdf-epub/releases/download/`, or with paths in the name, are ignored. The version must be `X.Y.Z` with ASCII digits only. The file for this system, its `.minisig` and `SHA256SUMS.txt` are looked up by exact name; if any is missing, it cannot update itself and “Download” opens the Release page.

   | Installation | File |
   |---|---|
   | Windows, installer | `pdf-epub-<v>-windows-x64-instalador.exe` |
   | Linux, `.deb` | `pdf-epub_<v>_amd64.deb` |
   | Linux, `.rpm` | `pdf-epub-<v>-1.x86_64.rpm` |
   | Linux, [AppImage](https://github.com/AppImage/appimagetool) | `pdf-epub-<v>-x86_64.AppImage` |
   | Android | `pdf-epub-<v>-android-arm64.apk` |

   The portable `.zip` and the `.tar.gz` do not update themselves.
4. **Download and verify.** First `SHA256SUMS.txt` (at most 64 KB) and the signature (4 KB) are read; the signature must decode and its signed comment must carry `file:<name>` of this file. Then the file is downloaded (at most 1 GB) to `<file>.part`, computing at the same time its SHA-256 and the BLAKE2b that [minisign](https://github.com/jedisct1/minisign) signs, with progress and Cancel. Only if **the checksum, the signature (with the public key `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`) and the name all match** is it renamed; otherwise everything is deleted. The download goes to the user's cache (`%LOCALAPPDATA%\pdf-epub\actualizacion` on Windows, `~/.cache/pdf-epub/actualizacion` on Linux, the app's folder on Android) and only keeps the latest.
5. **Install**, if no conversion is running (if one is, it waits for it to finish):
   - **Windows:** launches the installer with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /REABRIR=1 /LANG=<es|ca|en>` and closes. The installer waits for the app to finish (through the *mutex*), installs over it and, with `/REABRIR=1`, opens it again.
   - **Linux, `.deb` and `.rpm`:** the package manager through [polkit](https://github.com/polkit-org/polkit) (`pkexec`, by its full path, because it does not use the user's `PATH`): `apt-get install`, `dnf install -y` or `zypper --non-interactive install --allow-unsigned-rpm` and, if there is none, `rpm -U --nosignature`. The packages carry no `rpm` signature: their authenticity has already been checked with the checksum and the [minisign](https://github.com/jedisct1/minisign) signature. As `root`, `pkexec` is not used. If the password window is closed (`pkexec` gives 126), it is taken as cancelled.
   - **Linux, [AppImage](https://github.com/AppImage/appimagetool):** copies the new file next to the old one, as `.pdf-epub-actualizacion.part` with `755` permissions, and renames it over the old one. Then the new one is opened, without the old [AppImage](https://github.com/AppImage/appimagetool)'s variables (`APPIMAGE`, `APPDIR`, `ARGV0`, `OWD`).
   - **Android:** opens the system installer. The first time it opens “Install unknown apps” and carries on by itself on return. If the installer is closed without installing, “Update” opens it again without downloading again.
6. **Afterwards.** When the new version opens, it says “Updated to version X” (in green, with “What's new”).

**Updater tests.** Eight automatic tests (versions, odd or tampered GitHub responses, names with paths, checksums, signatures and how often to search) and one more, marked as ignored (`--ignored`), against the real GitHub (the latest Release of the [Slint](https://github.com/slint-ui/slint) repository, only to check HTTPS and parsing). End to end, `herramientas/probar-actualizacion.sh` uses a server that imitates GitHub (`herramientas/servidor-actualizaciones.py`, on `127.0.0.1` only) and a throwaway [minisign](https://github.com/jedisct1/minisign) key: it builds the app with the `pruebas-actualizacion` feature (which changes, at build time, where it downloads from and with which key it verifies: `PDF_EPUB_PRUEBAS_URL` and `PDF_EPUB_PRUEBAS_CLAVE`) and version 0.9.0 searches, downloads, verifies and installs 0.9.1 and opens the new one; with `--manipular`, the server changes one byte of the file and the app must reject it and keep the old version. It is tested with the [AppImage](https://github.com/AppImage/appimagetool), the `.deb` (Ubuntu), the `.rpm` (Fedora), the Windows installer and the APK in the emulator.

## 🧠 Key decisions and why

| Decision | Why |
|---|---|
| **[Rust](https://github.com/rust-lang/rust)** for the core and the interface | Native executable with no interpreter or virtual machine, start-up in milliseconds, safe parallelism and the same core for Windows, Linux and Android. The terminal command weighs about 2.4 MB |
| **[PDFium](https://pdfium.googlesource.com/pdfium/)** to read PDFs | It is Chromium's reader; it gives text with position, size and style, images, bookmarks and metadata, and renders pages. BSD license, with binaries for all three platforms. Other PDF libraries under the AGPL license would force the app to be AGPL too |
| **Hand-written EPUB** (own ZIP and XML, no EPUB library) | Full control of the cover, table of contents, *page-list*, notes and CSS, and it weighs almost nothing |
| **Own OCR on top of `ort`** rather than a ready-made OCR library | An OCR library added about 248 dependencies and 11 MB; the own OCR raises the executable from 1.9 to 2.35 MB and gives the same accuracy. `ort` runs in `load-dynamic` with no downloads: it uses Microsoft's official [ONNX Runtime](https://github.com/microsoft/onnxruntime), not another distributor's |
| **[PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny** | In the comparison (13 pages of prose) it gave 0.32 % character error, twice as fast (0.54 s per page) and half the size (6 MB) of PP-OCRv5 *mobile* with the Latin recognizer, with equivalent accuracy in practice |
| **Full [ONNX Runtime](https://github.com/microsoft/onnxruntime)** rather than [tract](https://github.com/sonos/tract) (pure [Rust](https://github.com/rust-lang/rust)) | [tract](https://github.com/sonos/tract) cannot parse the `Resize` operation of the detectors. It is heavier (35 MB on Linux, 21 on Windows and about 18 per architecture on Android), but simpler and more robust |
| **OCR always inside the package** | So everything works offline from the first moment, even if the installer and the APK grow. It is only loaded if needed |
| **Language detected by function words** rather than a statistical model | It gets every test PDF right and the executable goes from 16 MB to 1.9 MB |
| **Automatic mode per document and per page** | Text books reflow; comics and maps go as images; scans with prose go through OCR; and inside a book, plates and drawings stay as images (a karyotype that OCR read as “1111”) |
| **`.epub.part` and rename** | Cancelling or failing never leaves a half-written EPUB, and the PDF is never touched |
| **No questions during a conversion** | Everything comes from the saved settings: so it works the same from the window, the context menu and “Open with” |
| **Settings in a hand-written `config.toml`** | There are only keys with numbers and booleans: no TOML library is needed, and an odd value is ignored |
| **A single window** with a local port and a random key, and a lock file | With the context menu, Windows opens one process per file, all at once; the main one is the one that holds `instancia.bloqueo` and the others hand it their files as soon as it listens. Without the key, the message is ignored |
| **Each system's own style:** Fluent on Windows and Linux, Material on Android | So the app looks at home. On Linux, Fluent is used rather than [Qt](https://code.qt.io/cgit/qt/qtbase.git/): [Slint](https://github.com/slint-ui/slint)'s `qt` style needs the [Qt](https://code.qt.io/cgit/qt/qtbase.git/) libraries at run time, and the app has to work the same in an [AppImage](https://github.com/AppImage/appimagetool), a `.deb` or the portable one, on any desktop |
| **[Slint](https://github.com/slint-ui/slint)**, the same interface on all three platforms | Native in [Rust](https://github.com/rust-lang/rust), light (no browser), accessible and with Android support in [Rust](https://github.com/rust-lang/rust). [Slint](https://github.com/slint-ui/slint)'s royalty-free license only asks that its use be stated, and “About” carries `AboutSlint`; the app remains MIT |
| **Android with minimal [Java](https://github.com/openjdk/jdk) and no [Gradle](https://github.com/gradle/gradle)** | [Java](https://github.com/openjdk/jdk) is only needed for what exists only in the Android API (intents, permissions, notifications, service). Building with the SDK tools keeps the APK small and the process reproducible |
| **“All files access” on Android** (with a fallback folder) | When opening a PDF from another app, Android grants permission to read it, not to write to its folder. With that permission the EPUB goes next to the PDF; without it, to `Download/pdf-epub/` |
| **[minisign](https://github.com/jedisct1/minisign) in addition to SHA-256**, and the file name inside the signed comment | The checksum sits in the same Release and proves nothing if someone tampers with it; the signature, with the key kept outside GitHub, does. The signed name prevents a genuine file from another version from being accepted |
| **[ureq](https://github.com/algesten/ureq) with [rustls](https://github.com/rustls/rustls) and [ring](https://github.com/briansmith/ring)** and the roots from [webpki-roots](https://github.com/rustls/webpki-roots) | A small HTTPS client, with no [OpenSSL](https://github.com/openssl/openssl) or [CMake](https://github.com/Kitware/CMake) ([aws-lc-rs](https://github.com/aws/aws-lc-rs) would need [CMake](https://github.com/Kitware/CMake) and C++ for Android and Windows). What gets installed does not rely on TLS but on the signature |
| **Build on AlmaLinux 9** | With glibc 2.34, the package works on any distribution from Ubuntu 22.04 and Debian 12 |
| **[AppImage](https://github.com/AppImage/appimagetool) with `type2-runtime`** | It does not need `libfuse2`, which many distributions no longer ship |
| **Per-user Windows installer** | No administrator permissions, and the `HKCU` registry for the context menu |
| **Texts added to the EPUB, in the book's language** | The reader (with its dictionary and hyphenation) and the book have to match, even if the interface is in another language |
| **Translated core errors** | Each error has its text in all three languages: Spanish does not appear with the interface in Catalan or English |

## 📄 Licenses

The app is [MIT](../LICENSE). Third-party libraries and their licenses are in the [README](../README_en.md#-credits-and-third-party-libraries); keys and publishing, in [SECURITY_en.md](../SECURITY_en.md).
