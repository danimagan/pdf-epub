[Castellano](SECURITY.md) · [Català](SECURITY_ca.md) · **English**

# 🔒 Security policy

This policy applies to **Conversor PDF a EPUB** (**pdf->epub**): the Windows, Linux and Android app, the `pdf-epub` command and the packages published in [Releases](https://github.com/danimagan/pdf-epub/releases).

## 📌 Supported versions

| Version | Support |
|---|---|
| The latest one published in Releases (`1.0.x`) | ✅ Fixed |
| Earlier ones | ❌ Update before reporting |

Only the latest version is fixed. The app tells you about new ones and updates from *Settings › Check now* (or on startup, once a day at most).

## 📣 How to report a vulnerability

Report **privately**, never in a public issue:

1. Open the repository's **Security** tab and click **Report a vulnerability** ([GitHub private report](https://github.com/danimagan/pdf-epub/security/advisories/new)).
2. Explain what happens, with which version and on which system, and how to reproduce it.
3. If a PDF is needed to reproduce it, describe it or generate a small one with a script. Do not attach copyrighted books or personal documents.

> [!WARNING]
> Do not post the details of a security flaw in an issue, a comment or a discussion before it is fixed.

There is no email address for this: GitHub's private report is the only channel. Once the problem is fixed, a new version will be published and, where appropriate, a GitHub security advisory.

## 🎯 What is in scope

| In scope | Out of scope |
|---|---|
| The conversion (`crates/nucleo`), the `pdf-epub` command and the app (`crates/app`) | Flaws in [PDFium](https://pdfium.googlesource.com/pdfium/), [ONNX Runtime](https://github.com/microsoft/onnxruntime), [Slint](https://github.com/slint-ui/slint) and other libraries: report them to their authors (but tell us if they affect this app) |
| The updater and the checksum and signature check | The Windows SmartScreen warning: it is expected (see below) |
| The packages of each Release and the GitHub Actions workflow that builds and signs them | The EPUB readers that open the result |
| System integration: context menu, “Open with” and communication between windows | PDFs that give an ugly result but harm nothing: open a normal issue |

## 🧱 Security model

### Converting does not use the network

The conversion core has no network code: its only dependencies are [pdfium-render](https://github.com/ajrcarey/pdfium-render), [image](https://github.com/image-rs/image), [zip](https://github.com/zip-rs/zip2) and, for OCR, [ort](https://github.com/pykeio/ort) in `load-dynamic` mode (it downloads nothing: [ONNX Runtime](https://github.com/microsoft/onnxruntime) and the models ship inside the package). The network is used only by the updater, to look for new versions (once a day at most) and to download them when you click “Update”. On Android, the internet permission exists only for that.

### Safe writing and an untouched PDF

- The PDF is opened read-only and is **never modified**.
- The EPUB is first written to `<name>.epub.part` and, when finished, renamed to `<name>.epub`. If the conversion is cancelled or fails, the `.part` is deleted: a half-written EPUB is never left behind.
- The destination always comes from the PDF's path (same name, different extension), never from its content. If an `.epub` already exists, by default it is left alone (you can choose to replace it or number the new one).
- Settings are saved the same way: a temporary file, then a rename.

### PDFs are untrusted input

A PDF can be crafted to attack the program that opens it. That is why:

- It is read with [PDFium](https://pdfium.googlesource.com/pdfium/) (Chromium's reader) in the [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) build **without JavaScript or XFA**; the app only extracts text, images, bookmarks and metadata, and runs nothing found inside.
- The file's `%PDF-` signature is checked, not just the extension.
- All PDF text that ends up in the EPUB is XML-escaped, and the control characters XML does not allow are removed.
- The size of the images that get drawn is bounded (a maximum scale and a maximum side in pixels).
- A PDF that asks for a password is not opened and nothing is asked.

> [!NOTE]
> [PDFium](https://pdfium.googlesource.com/pdfium/) does not run in an isolated process (*sandbox*), and the app sets no limit of its own on the number of pages or the size of the PDF: a huge or malicious PDF can use a lot of memory or time. You can cancel the conversion at any moment.

### The updater only installs what is genuine

The app looks for the latest version on the GitHub API and, if there is a new one, tells you. **It installs nothing unless you click “Update”.** After that:

| Check | What it prevents |
|---|---|
| It only accepts files whose address starts with `https://github.com/danimagan/pdf-epub/releases/download/`, with mandatory HTTPS, file names without paths and at most 5 redirects | Downloads from another repository or writing outside the downloads folder |
| Maximum sizes: 4 MB for GitHub's response, 64 KB for the checksums, 4 KB for the signature and 1 GB for the file | Tampered responses that fill memory or disk |
| The file's **SHA-256 checksum** must match the one in `SHA256SUMS.txt` | Corrupted or altered downloads |
| The file's **[minisign](https://github.com/jedisct1/minisign) signature** must be valid with the public key built into the app (checked with [minisign-verify](https://github.com/jedisct1/rust-minisign-verify)) | A tampered Release, even if someone changes the checksums too |
| The signed comment must name that very file (`file:<name>`) | Passing off a genuine file from another version or another system |
| If anything fails, the download is deleted and a red notice is shown; only the latest download is kept | Leaving dubious files on disk |
| It does not install during a conversion: it waits for it to finish | Cutting a conversion short |

Each system then installs in its own way:

- **Windows (installer):** runs the [Inno Setup](https://github.com/jrsoftware/issrc) installer silently, which waits for the app to close, installs over it and reopens it. It installs for your user only, with no administrator rights, and it does not let you go back to an older version without asking.
- **Linux (`.deb` and `.rpm`):** installs with the package manager through [polkit](https://github.com/polkit-org/polkit) (`pkexec`), which asks for your password in a system window; the app never sees it.
- **Linux ([AppImage](https://github.com/AppImage/appimagetool)):** copies the new file next to the old one and renames it over it: you end up with the old one or the new one, never a half-written one.
- **Android:** opens the system installer. Android only accepts an APK signed with the same key as the one already installed.
- The Windows portable version and the Linux `.tar.gz` **do not update themselves**: they only notify you.

Checking the checksum and the signature does not depend on HTTPS: even if someone intercepted the connection, a file that is not signed with the project's key is not installed.

### Publishing and supply chain

- Releases are produced by a GitHub Actions workflow ([`compilar.yml`](.github/workflows/compilar.yml)) when a `vX.Y.Z` tag is pushed. It publishes only if the tests of every package first pass on Windows Server 2022 and 2025, on ten Linux distributions and on an Android emulator. Only the job that publishes has the write permissions (`contents`, `id-token`, `attestations`).
- Each Release includes `SHA256SUMS.txt`, a [minisign](https://github.com/jedisct1/minisign) signature `<file>.minisig` for every file (verified in the workflow itself with the app's public key) and, once the repository is public, a **build provenance attestation** for every file made with [actions/attest-build-provenance](https://github.com/actions/attest-build-provenance), which you check with the [GitHub CLI](https://github.com/cli/cli) (see *Verify the download* in the [README](README_en.md#-verify-the-download)).
- Everything external that is bundled has a **pinned version and SHA-256 checksum** in the scripts and is rejected if they do not match: [PDFium](https://pdfium.googlesource.com/pdfium/) (built by [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries), whose attestation has been verified), [ONNX Runtime](https://github.com/microsoft/onnxruntime) (Microsoft's official package, not another distributor's), the [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) models, [nfpm](https://github.com/goreleaser/nfpm), the [AppImage](https://github.com/AppImage/appimagetool) runtime and [EPUBCheck](https://github.com/w3c/epubcheck).
- `Cargo.lock` is in the repository and the workflow builds with `--locked`. [ort](https://github.com/pykeio/ort) is pinned to a reviewed *commit*. New dependencies are reviewed before being added: their build code, their downloads and their access to credentials, without running them.
- System integration (the Windows registry, scripts and menus of the Linux file managers) is written only in your user's area; it is removed on uninstall and, for the context menu, also when you turn the option off.
- So that there is a single window, instances of the app talk to each other over `127.0.0.1` with a random key that only your user can read; a message without that key is ignored.

### Keys

| Key | What for | Where it is |
|---|---|---|
| [minisign](https://github.com/jedisct1/minisign) secret key (Ed25519, password-protected) | Signing every Release file | In a GitHub Actions secret and in a copy held by the author outside the repository |
| [minisign](https://github.com/jedisct1/minisign) public key | Checking signatures | Inside the app and in the README |
| APK keystore | Signing the Android APK | In a GitHub Actions secret and in a copy held by the author outside the repository |

**No secret key is in the repository** (`*.key` and `*.keystore` are in `.gitignore`). The workflow writes the key to a file only its user can read and deletes it when done. Because the public key is built into the app, changing keys would require installing a new version by hand; and without the APK key, phones would not accept updates.

### What it does not cover

- **The Windows installer has no code signature** from a commercial authority: Windows SmartScreen warns that it is “not commonly downloaded”. Check the checksum and the signature before opening it.
- **The `.rpm` packages carry no `rpm` signature**: their authenticity comes from the checksum, the [minisign](https://github.com/jedisct1/minisign) signature and the attestation. That is why on openSUSE you have to install with `--allow-unsigned-rpm`.
- **On Android** you need to allow “Install unknown apps” and, to save the EPUB next to the PDF, “All files access”. The app uses that permission only to read the PDFs you give it and to write the EPUBs; without it, it writes to `Download/pdf-epub/`.

Thank you for helping to make the app safer.
