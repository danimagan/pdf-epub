[Castellano](README.md) · [Català](README_ca.md) · **English**

[![Version](https://img.shields.io/github/v/release/danimagan/pdf-epub?label=version&color=blue)](https://github.com/danimagan/pdf-epub/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Platforms: Windows, Linux and Android](https://img.shields.io/badge/platforms-Windows%20%C2%B7%20Linux%20%C2%B7%20Android-lightgrey)](#-platforms-and-downloads)
[![Build status](https://img.shields.io/github/actions/workflow/status/danimagan/pdf-epub/compilar.yml?label=build)](https://github.com/danimagan/pdf-epub/actions/workflows/compilar.yml)
[![Tests status](https://img.shields.io/github/actions/workflow/status/danimagan/pdf-epub/pruebas.yml?branch=main&label=tests)](https://github.com/danimagan/pdf-epub/actions/workflows/pruebas.yml)
[![Made with Rust](https://img.shields.io/badge/made%20with-Rust-orange)](https://github.com/rust-lang/rust)

# 📖 Conversor PDF a EPUB

**Conversor PDF a EPUB** (**pdf->epub**) converts PDF to **EPUB 3** on your own computer and **offline**: your books never leave it. Drag in one PDF, several or a folder, and each EPUB appears next to its PDF, with the same name and no questions asked. It runs on **Windows, Linux and Android**, with books in **Spanish, Catalan and English** (the app is available in those three languages too). It reads scanned PDFs with **OCR**, keeps **footnotes**, the **table of contents** and the **cover**, and the EPUBs it produces pass [EPUBCheck](https://github.com/w3c/epubcheck), the official validator, with no errors or warnings.

![Home screen of Conversor PDF a EPUB](docs/capturas/en/escritorio-inicio.png)

## ✨ What it does

- **No questions, no connection.** One PDF, several or a folder (with its subfolders, if you want). The EPUB is saved next to the PDF with its name: `My book.pdf` → `My book.epub`. Converting never uses the internet.
- **Books in three languages.** It detects whether the PDF is in Spanish, Catalan or English (or you can set it in Settings). The language goes into the EPUB metadata, decides how words split by a hyphen are joined (in Catalan, the geminated l as well: `col·lecció`) and is the language of the texts the app adds to the book (Contents, Cover, Page…), which need not match the interface language.
- **An EPUB like one from a shop.** A cover; a navigable table of contents with levels, taken from the PDF bookmarks or, if there are none, from the headings it detects; chapters cut in the right places; paragraphs that flow, also from one page to the next; italics and bold; images where they were; headers, footers and page numbers removed; **pop-up footnotes**; and a list of the original page numbers (*page-list*), for the readers that show it.
- **OCR for scanned pages, offline.** It uses the [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny models on [ONNX Runtime](https://github.com/microsoft/onnxruntime), and only loads them if there are scanned pages. If the OCR is unsure about enough words, the summary flags the book as “OCR, please check”.
- **Comics, magazines and maps.** If the PDF has almost no text and is not a scanned book, or if you choose so, each page goes in as an image (fixed layout). Inside a text book, plates, tables and vector drawings go in as images so they do not fall apart.
- **Comfortable.** A single window with a queue (what you drop while it converts is added), progress, instant Cancel and a summary with cards; a context menu in the file manager; “Open with” and “Share” on Android; background mode; light or dark theme; the system text size; keyboard and screen reader support.
- **Fast and light.** The terminal command weighs about 2.4 MB and a text book of hundreds of pages converts in a few seconds.
- **Updates with guarantees.** It checks for new versions at most once a day and only installs one if its SHA-256 checksum and its [minisign](https://github.com/jedisct1/minisign) signature both match.

> [!NOTE]
> This app does not translate: the EPUB comes out in the language of the PDF. It does not open PDFs that ask for a password to open either (they are marked “Protected” and it asks nothing); those that only have owner restrictions (no printing, no copying) are converted.

## 📸 Screenshots

| Converting | Summary (dark theme) |
|---|---|
| <img src="docs/capturas/en/escritorio-convirtiendo.png" width="380" alt="Converting screen: list of files with their progress, the OCR of one of them and the total"> | <img src="docs/capturas/en/escritorio-resumen.png" width="380" alt="Finished screen: cards by status and the list of created EPUBs"> |

<details>
<summary>Settings and Android</summary>

| Settings | Android: home | Android: summary (dark theme) |
|---|---|---|
| <img src="docs/capturas/en/escritorio-configuracion.png" width="300" alt="Settings screen with the conversion mode, OCR and language of the books"> | <img src="docs/capturas/en/android-inicio.png" width="200" alt="Home screen on Android"> | <img src="docs/capturas/en/android-resumen.png" width="200" alt="Summary screen on Android"> |

</details>

## 💻 Platforms and downloads

Download the latest version from [Releases](https://github.com/danimagan/pdf-epub/releases/latest).

| System | What to download | Updates itself from the app |
|---|---|---|
| Windows 10/11 (x64), the easiest | `pdf-epub-<version>-windows-x64-instalador.exe` | ✅ |
| Windows 10/11 (x64), no installation | `pdf-epub-<version>-windows-x64-portable.zip` | ❌ (it tells you when there is a new version) |
| Ubuntu 22.04+, Debian 12+, Linux Mint… | `pdf-epub_<version>_amd64.deb` | ✅ |
| Fedora, AlmaLinux/Rocky/RHEL 9+, openSUSE | `pdf-epub-<version>-1.x86_64.rpm` | ✅ |
| Any x86_64 Linux with glibc 2.34+ ([AppImage](https://github.com/AppImage/appimagetool)) | `pdf-epub-<version>-x86_64.AppImage` | ✅ (replaces the file) |
| x86_64 Linux, no installation | `pdf-epub-<version>-linux-x86_64.tar.gz` | ❌ |
| Android 9+ (arm64) | `pdf-epub-<version>-android-arm64.apk` | ✅ |

Each Release includes, with the file names of that version already filled in, the instructions to install, uninstall and verify the download: **`INSTALAR-<version>.md`** (Spanish), `INSTALAR-<version>_ca.md` (Catalan) and `INSTALAR-<version>_en.md` (English), and the same as `.txt` to open with Notepad. The template is in [`INSTALAR_en.md`](packaging/instalar/INSTALAR_en.md).

> [!WARNING]
> **Windows SmartScreen** may warn that the installer is “not commonly downloaded”, because it is not signed with a commercial code-signing certificate. Before opening it, [verify the download](#-verify-the-download). If it matches, click “More info › Run anyway”.

## 🚀 Usage

### The window

1. Open **Conversor PDF a EPUB** and drop PDFs or folders onto the window, or click “Choose PDF…” or “Choose folder…” (`Ctrl+O` and `Ctrl+Shift+O`).
2. It starts on its own. The *Converting* screen shows each file with its phase (“OCR · page 23 of 40”, “Writing the EPUB…”) and the total. If you drop more PDFs, they are added to the queue. **Cancel** stops at once and leaves no half-written files.
3. The *Summary* groups the result into cards; click one to see only those files. From there you can open each EPUB, open the folder, copy the summary or go back Home.

Other shortcuts: `Ctrl+,` opens Settings and `Esc` goes back.

| Status | Meaning |
|---|---|
| 🟢 **Converted** | The EPUB has just been created |
| 🟢 **Already existed** | There was already an `.epub` with that name and it was left untouched (depending on Settings) |
| 🟠 **OCR, please check** | The OCR is unsure about enough words: the text may contain errors |
| 🟠 **As images** | Converted into page images (comic, magazine or a scan without reliable text) |
| 🔴 **Protected** | The PDF asks for a password to open: it is not converted |
| 🔴 **Error** | It is damaged, not a PDF, or the folder cannot be written to; the reason is shown on the row |

### Context menu and “Open with”

Convert without opening the app first:

| System | How |
|---|---|
| Windows | Right-click a PDF: “pdf->epub”. On a folder, a folder background or a drive: “pdf->epub › This folder only” or “Including subfolders”. In Windows 11, under “Show more options”. Also in the “Open with” list of PDFs. It installs for your user, with no administrator rights. |
| Linux | “Open with” and the launcher in the applications menu. In [Nautilus](https://gitlab.gnome.org/GNOME/nautilus), a “pdf->epub” submenu with “Convert” and “Convert · Including subfolders”; in [Nemo](https://github.com/linuxmint/nemo) and [Dolphin](https://invent.kde.org/system/dolphin) (KDE 5 and 6), the equivalent actions. |
| Android | “pdf->epub” shows up in “Open with” when you tap a PDF and in “Share” (one or several PDFs from any app). A notification with a progress bar and “Cancel” accompanies the conversion, and the final one opens the EPUB. |

The option *When using “pdf->epub” from outside the app* decides what happens: **Show the window** (default) or **In the background**: an icon next to the clock shows the progress (with a menu “Show the window” and “Cancel”), a system notice says when it finishes, and the app closes by itself after 30 seconds if you do not open the window. On a desktop without a tray (GNOME without the AppIndicator extension) there is no icon, but there is the notice. On Android, in the background you only see the notifications.

The context menu is **on** by default with the installer, the `.deb` and the `.rpm`, and **off** with the portable version, the [AppImage](https://github.com/AppImage/appimagetool) and the `.tar.gz` (those do not touch your system unless you ask); you change it in Settings.

On Android, the EPUB is saved next to the PDF if you give the app the “All files access” permission (it asks the first time). Without it, it goes to `Download/pdf-epub/`. Converting a folder needs that permission.

### Command line

The same core, without a window, for scripts and tests: `pdf-epub [options] <file.pdf | folder>...`.

```bash
pdf-epub book.pdf                         # book.epub, next to the PDF
pdf-epub ~/Books                          # every PDF in the folder and its subfolders
pdf-epub --simulacion ~/Books             # says what it would do, writes nothing
pdf-epub --modo paginas comic.pdf         # pages as images
pdf-epub --idioma en --sustituir book.pdf
```

The option names are in Spanish, like the rest of the tool.

| Option | What it does |
|---|---|
| `--modo <auto\|texto\|paginas>` | Reflowable text or pages as images (default `auto`: decided per document) |
| `--sustituir` / `--numerar` | If the `.epub` already exists: replace it, or create `name (2).epub` (by default it is left alone) |
| `--sin-subcarpetas` | In folders, do not enter the subfolders |
| `--sin-imagenes` | Remove the images (lighter EPUB) |
| `--sin-portada` | No cover |
| `--con-cabeceras` | Do not remove headers, footers or page numbers |
| `--imagenes-px <n>` | Longest side of the images (default 1200; `0` = original) |
| `--estilo <clasico\|moderno>` | Text style |
| `--idioma <es\|ca\|en>` | Language of the books (detected by default) |
| `--sin-ocr` | Do not run scanned pages through OCR (they go in as images) |
| `--ocr-todas` | Run every page through OCR, even those with text |
| `--notas-al-final` | Footnotes as ordinary links, without the pop-up |
| `--ocr <folder>` / `--pdfium <folder>` | Where the OCR and the [PDFium](https://pdfium.googlesource.com/pdfium/) library are (by default, next to the executable) |
| `--simulacion` | Says what it would do, writes nothing |
| `-h`, `--help` · `-V`, `--version` | Help and version |

It exits with code 0 if all goes well, 1 if some file fails and 2 if the options are not valid. Where the command is:

| Installation | Command |
|---|---|
| `.deb`, `.rpm` | `pdf-epub` (on the `PATH`) |
| Windows installer | `pdf-epub.exe`, in the install folder |
| [AppImage](https://github.com/AppImage/appimagetool) | `./pdf-epub-<version>-x86_64.AppImage pdf-epub book.pdf` |
| `.tar.gz`, Windows portable | `pdf-epub` (`pdf-epub.exe`), inside the unpacked folder |

## 🔧 Settings

Everything is saved instantly and applied to the next conversion. Nothing is ever asked during a conversion. It is saved in `config.toml`: `%APPDATA%\pdf-epub` on Windows and `~/.config/pdf-epub` on Linux (it honours `XDG_CONFIG_HOME`).

| Option | Values | Default |
|---|---|---|
| Conversion mode | Automatic · Reflowable text (book) · Pages as images | Automatic |
| OCR (text recognition) | Only on pages without text · Never · Always | Only on pages without text |
| Language of the books | Automatic · Castellano · Català · English | Automatic |
| Include images | Yes / No (without them, the EPUB is text only) | Yes |
| Image quality | High (1600 px) · Balanced (1200 px) · Light (800 px) · Original | Balanced |
| Cover | Yes (the first page of the PDF) / No | Yes |
| Remove headers, footers and page numbers | Yes / No | Yes |
| Pop-up footnotes | Yes / No | Yes |
| Text style | Classic (justified) · Modern (no indent) | Classic |
| If the EPUB already exists | Leave it as it is · Replace it · Create “Book (2).epub” | Leave it as it is |
| Include subfolders | Yes / No | Yes |
| Open the folder when finished | Yes / No | No |
| “pdf->epub” in the context menu (desktop) | Yes / No | Yes with the installer, `.deb` and `.rpm`; No for the rest |
| When using “pdf->epub” from outside the app | Show the window · In the background | Show the window |
| App language | System default · Español · Català · English | System default (if it is none of the three, Spanish) |
| Theme | System default · Light · Dark | System default |
| Text size | System default · Custom (80 to 225 %) | System default |
| Check for updates on startup | Yes / No | Yes |

## 🔒 Privacy

- **Converting never uses the network.** It works the same in airplane mode. Your PDFs and EPUBs never leave your computer.
- **The network is only used to check for updates**, at most once a day and only if *Check for updates on startup* is on (the “Check now” button works even if it is off). The check is one request to the GitHub API to find out which is the latest published version: it sends nothing of yours (as with any web request, GitHub sees your IP address and the app name, `pdf-epub/<version>`). If there is a new version, it tells you; nothing is downloaded or installed until you click “Update”.
- No telemetry, no accounts and no ads.
- So that there is a single window, instances of the app talk to each other over a local connection (`127.0.0.1`) protected by a random key that only your user can read.

## ✅ Verify the download

Each file in the Release can be checked in three ways, from least to most assurance. It is best to use more than one.

| Method | What it proves |
|---|---|
| SHA-256 checksum | That the file was not corrupted or changed during the download |
| [minisign](https://github.com/jedisct1/minisign) signature | That it was signed by the project's key (it cannot be forged even if someone tampers with the Release) |
| Build provenance attestation | That it was built by this repository's GitHub Actions workflow |

> [!IMPORTANT]
> The app itself checks the checksum and the [minisign](https://github.com/jedisct1/minisign) signature before installing an update. If they do not match, it installs nothing.

**1. SHA-256 checksum.** The Release includes `SHA256SUMS.txt`: download it next to the file.

```powershell
# Windows (PowerShell): compare the result with the file's line in SHA256SUMS.txt
Get-FileHash .\pdf-epub-<version>-windows-x64-instalador.exe -Algorithm SHA256
```

```bash
# Linux: check the files you have downloaded
sha256sum -c SHA256SUMS.txt --ignore-missing
```

**2. [minisign](https://github.com/jedisct1/minisign) signature.** Each file has its `<file>.minisig`. With [minisign](https://github.com/jedisct1/minisign) and the project's public key:

```bash
minisign -Vm <file> -P RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk
```

Public key: `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`

**3. Build provenance attestation.** With the [GitHub CLI](https://github.com/cli/cli) (`gh`):

```bash
gh attestation verify <file> -R danimagan/pdf-epub
```

**APK certificate (for advanced users).** The APK is signed with the app's key. With `apksigner verify --print-certs` (from [apksigner](https://android.googlesource.com/platform/tools/apksig), included in the Android SDK build-tools), the certificate's SHA-256 fingerprint must be:

```text
58:13:33:21:8E:A0:86:78:11:EB:9E:93:C7:CA:6B:DF:3F:74:C6:60:7F:8F:C9:F1:15:3D:B0:37:7E:38:BA:55
```

To report a security problem, see [SECURITY_en.md](SECURITY_en.md).

## 🧰 Development

The project is a [Cargo](https://github.com/rust-lang/cargo) workspace in [Rust](https://github.com/rust-lang/rust): `crates/nucleo` (the conversion, with no interface or network), `crates/cli` (the `pdf-epub` command) and `crates/app` (the [Slint](https://github.com/slint-ui/slint) interface for Windows, Linux and Android). To build on Linux:

```bash
herramientas/recursos.sh linux-x64     # downloads PDFium, ONNX Runtime and the OCR models, checking their SHA-256
PDF_EPUB_COPIAR=1 herramientas/recursos.sh linux-x64   # ...and copies them to target/release for development
cargo build --release -p pdf-epub-app -p pdf-epub
```

The architecture, the conversion process, how each platform is packaged, the tests and the design decisions are in [docs/NOTAS-TECNICAS_en.md](docs/NOTAS-TECNICAS_en.md). The changes of each version are in [CHANGELOG_en.md](CHANGELOG_en.md).

## 🙏 Credits and third-party libraries

Conversor PDF a EPUB stands on the work of others. The app's “About” screen lists them too, with [Slint](https://github.com/slint-ui/slint)'s `AboutSlint`, which its royalty-free license requires.

| Component | What it is for | License |
|---|---|---|
| [PDFium](https://pdfium.googlesource.com/pdfium/), in the [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) builds | Reading the PDFs: text with its style, images, bookmarks and metadata | BSD 3-Clause |
| [pdfium-render](https://github.com/ajrcarey/pdfium-render) | [Rust](https://github.com/rust-lang/rust) binding to [PDFium](https://pdfium.googlesource.com/pdfium/) | MIT or Apache-2.0 |
| [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) ([PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny models) | Recognising the text of scanned pages | Apache-2.0 |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | Running the OCR models | MIT |
| [ort](https://github.com/pykeio/ort) | [Rust](https://github.com/rust-lang/rust) binding to [ONNX Runtime](https://github.com/microsoft/onnxruntime) | MIT or Apache-2.0 |
| [Slint](https://github.com/slint-ui/slint) | Graphical interface | [Slint](https://github.com/slint-ui/slint) royalty-free license |
| [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) | Icons on Windows and Linux | MIT |
| [Material Symbols](https://github.com/google/material-design-icons) | Icons on Android | Apache-2.0 |
| [winit](https://github.com/rust-windowing/winit) and [FemtoVG](https://github.com/femtovg/femtovg) | Window and drawing of the interface (used by [Slint](https://github.com/slint-ui/slint)) | Apache-2.0; MIT or Apache-2.0 |
| [image](https://github.com/image-rs/image) and [zip](https://github.com/zip-rs/zip2) | EPUB images and its ZIP archive | MIT or Apache-2.0; MIT |
| [ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls), [ring](https://github.com/briansmith/ring) and [webpki-roots](https://github.com/rustls/webpki-roots) | HTTPS connection to check for updates | MIT or Apache-2.0; Apache-2.0, ISC or MIT; ISC and Apache-2.0; CDLA-Permissive-2.0 |
| [sha2](https://github.com/RustCrypto/hashes) and [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) | Checking the checksum and signature of updates | MIT or Apache-2.0; MIT |
| [serde_json](https://github.com/serde-rs/json) | Reading GitHub's response | MIT or Apache-2.0 |
| [rfd](https://github.com/PolyMeilex/rfd), [arboard](https://github.com/1Password/arboard) and [sys-locale](https://github.com/1Password/sys-locale) | File dialogs, clipboard and system language (desktop) | MIT; MIT or Apache-2.0; MIT or Apache-2.0 |
| [zbus](https://github.com/z-galaxy/zbus) and [ksni](https://github.com/iovxw/ksni) | System notices and icon next to the clock on Linux | MIT; Unlicense |
| [windows-sys](https://github.com/microsoft/windows-rs) | Registry, `AssocQueryStringW` and the icon balloon on Windows | MIT or Apache-2.0 |
| [jni](https://github.com/jni-rs/jni-rs) | Talking to the [Java](https://github.com/openjdk/jdk) part of Android | MIT or Apache-2.0 |

[EPUBCheck](https://github.com/w3c/epubcheck) (BSD 3-Clause) is used to validate the EPUBs in the tests; it is not part of the app. The tools used to package and publish are listed in the [technical notes](docs/NOTAS-TECNICAS_en.md#-how-each-platform-is-built).

## 📄 License

[MIT](LICENSE) © 2026 danimagan. Third-party libraries keep their own licenses (table above).
