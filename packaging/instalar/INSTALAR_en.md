[Castellano](INSTALAR-{VERSION}.md) · [Català](INSTALAR-{VERSION}_ca.md) · **English**

# 📥 Install Conversor PDF a EPUB {VERSION}

“Conversor PDF a EPUB” (**pdf->epub**) converts PDF to EPUB offline. This guide tells you which file of this release to download, how to install it and how to check that it is genuine.

> [!NOTE]
> Conversion never uses the internet. The network is only used to check for updates (once a day at most).

## 🧭 Which file do I need?

| System | File | Updates itself from the app |
|---|---|---|
| Windows 10/11 (x64), the easiest | `pdf-epub-{VERSION}-windows-x64-instalador.exe` | ✅ |
| Windows 10/11 (x64), no installation | `pdf-epub-{VERSION}-windows-x64-portable.zip` | ❌ (it tells you when there is a new version) |
| Ubuntu 22.04+, Debian 12+, Linux Mint… | `pdf-epub_{VERSION}_amd64.deb` | ✅ |
| Fedora, AlmaLinux/Rocky/RHEL 9+, openSUSE | `pdf-epub-{VERSION}-1.x86_64.rpm` | ✅ |
| Any Linux with glibc 2.34+ | `pdf-epub-{VERSION}-x86_64.AppImage` | ✅ (replaces the file) |
| Linux, no installation | `pdf-epub-{VERSION}-linux-x86_64.tar.gz` | ❌ |
| Android 9+ (arm64) | `pdf-epub-{VERSION}-android-arm64.apk` | ✅ |

## 🪟 Windows

### Installer

1. Download `pdf-epub-{VERSION}-windows-x64-instalador.exe` and [check it](#-check-that-your-download-is-genuine).
2. Open it. It installs for your user only, **without administrator rights**, in `%LOCALAPPDATA%\Programs\pdf-epub`.
3. Choose the language (castellano, català or English): it is also the app's language.

It creates the “pdf→epub” shortcut in the Start menu (the desktop one is optional) and adds “pdf->epub” to the Explorer context menu (PDFs and folders, with “This folder only” and “Including subfolders”; in Windows 11, under “Show more options”) and to “Open with”. It also leaves the command-line tool `pdf-epub.exe` in the install folder.

> [!WARNING]
> Windows SmartScreen may warn that the installer is “not commonly downloaded”, because it is not signed with a commercial certificate. Check the download first with the checksum and the signature (below). If they match, click “More info › Run anyway”.

**Uninstall:** Settings › Apps › “Conversor PDF a EPUB” › Uninstall. It removes the context menu and “Open with”. Your settings are kept in `%APPDATA%\pdf-epub`; delete that folder if you want to remove them too.

### Portable

Unzip `pdf-epub-{VERSION}-windows-x64-portable.zip` anywhere and run `pdf-epub-app.exe`. The context menu is off by default (you can turn it on in Settings). It does not update itself: the app tells you when there is a new version.

**Remove:** in Settings turn off the context menu, then delete the folder.

## 🐧 Linux

The command-line tool `pdf-epub` is also installed by the `.deb` and the `.rpm` (it is in the `PATH`).

### Ubuntu, Debian, Linux Mint… (.deb)

```bash
sudo apt install ./pdf-epub_{VERSION}_amd64.deb
```

Uninstall: `sudo apt remove pdf-epub`. To update from the app, it asks for the system password.

### Fedora, AlmaLinux, Rocky, RHEL, openSUSE (.rpm)

```bash
# Fedora, AlmaLinux, Rocky, RHEL
sudo dnf install ./pdf-epub-{VERSION}-1.x86_64.rpm

# openSUSE
sudo zypper install --allow-unsigned-rpm ./pdf-epub-{VERSION}-1.x86_64.rpm
```

Uninstall: `sudo dnf remove pdf-epub` or `sudo zypper remove pdf-epub`. It updates from the app.

### AppImage

Works on any distribution with glibc 2.34 or later and does not need `libfuse2`. The format is [AppImage](https://github.com/AppImage/appimagetool).

```bash
chmod +x pdf-epub-{VERSION}-x86_64.AppImage
./pdf-epub-{VERSION}-x86_64.AppImage
```

The command-line tool is inside the same file:

```bash
./pdf-epub-{VERSION}-x86_64.AppImage pdf-epub book.pdf
```

It updates itself by replacing the file. The context menu is off by default. **Remove:** if you turned it on, turn it off first in Settings, then delete the file.

### Archive (.tar.gz)

Unpack `pdf-epub-{VERSION}-linux-x86_64.tar.gz` and run `pdf-epub/pdf-epub-app`. It does not update itself.

## 🤖 Android

1. Download `pdf-epub-{VERSION}-android-arm64.apk` (Android 9 or later, arm64) and [check it](#-check-that-your-download-is-genuine) if you wish.
2. Open it. Android will ask you to allow “Install unknown apps” for your browser or file manager.
3. The first time, the app asks for “All files access” so it can save each EPUB next to its PDF. Without that permission, EPUBs go to `Download/pdf-epub/`.

It updates from the app (Android's installer opens). Uninstall it like any other app.

## 🔒 Check that your download is genuine

Every file in the Release can be checked in three ways, from least to most assurance. It is best to use more than one.

| Method | What it proves |
|---|---|
| SHA-256 checksum | That the file was not corrupted or altered during the download |
| minisign signature | That it was signed with the project's key (it cannot be forged even if someone tampers with the Release) |
| Provenance attestation | That it was built by this repository's GitHub Actions workflow |

> [!IMPORTANT]
> The app itself checks the checksum and the minisign signature before installing an update. If they do not match, it installs nothing.

### 1. SHA-256 checksum

The Release includes `SHA256SUMS.txt`. Download it next to the file.

```powershell
# Windows (PowerShell): compare the result with the file's line in SHA256SUMS.txt
Get-FileHash .\pdf-epub-{VERSION}-windows-x64-instalador.exe -Algorithm SHA256
```

```bash
# Linux: check the files you have downloaded
sha256sum -c SHA256SUMS.txt --ignore-missing
```

### 2. minisign signature

Every file has its `<file>.minisig`. With [minisign](https://github.com/jedisct1/minisign) and the project's public key:

```bash
minisign -Vm <file> -P RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk
```

Public key: `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`

### 3. Provenance attestation

With the [GitHub CLI](https://github.com/cli/cli) (`gh`):

```bash
gh attestation verify <file> -R danimagan/pdf-epub
```

It proves that the file was built by this repository's GitHub Actions workflow.

### APK signing certificate (for advanced users)

The APK is signed with the app's key. You can see its fingerprint with `apksigner verify --print-certs` (from [apksigner](https://android.googlesource.com/platform/tools/apksig), included in the Android SDK build-tools). The certificate's SHA-256 fingerprint must be:

```text
58:13:33:21:8E:A0:86:78:11:EB:9E:93:C7:CA:6B:DF:3F:74:C6:60:7F:8F:C9:F1:15:3D:B0:37:7E:38:BA:55
```
