**Castellano** · [Català](INSTALAR-{VERSION}_ca.md) · [English](INSTALAR-{VERSION}_en.md)

# 📥 Instalar Conversor PDF a EPUB {VERSION}

«Conversor PDF a EPUB» (**pdf->epub**) convierte PDF a EPUB sin conexión. Esta guía te dice qué archivo de esta versión descargar, cómo instalarlo y cómo comprobar que es el auténtico.

> [!NOTE]
> La conversión no usa internet nunca. La red solo se usa para buscar actualizaciones (como mucho una vez al día).

## 🧭 ¿Qué archivo necesito?

| Sistema | Archivo | Se actualiza solo desde la app |
|---|---|---|
| Windows 10/11 (x64), lo más cómodo | `pdf-epub-{VERSION}-windows-x64-instalador.exe` | ✅ |
| Windows 10/11 (x64), sin instalar | `pdf-epub-{VERSION}-windows-x64-portable.zip` | ❌ (te avisa de que hay versión nueva) |
| Ubuntu 22.04+, Debian 12+, Linux Mint… | `pdf-epub_{VERSION}_amd64.deb` | ✅ |
| Fedora, AlmaLinux/Rocky/RHEL 9+, openSUSE | `pdf-epub-{VERSION}-1.x86_64.rpm` | ✅ |
| Cualquier Linux con glibc 2.34+ | `pdf-epub-{VERSION}-x86_64.AppImage` | ✅ (sustituye el archivo) |
| Linux, sin instalar | `pdf-epub-{VERSION}-linux-x86_64.tar.gz` | ❌ |
| Android 9+ (arm64) | `pdf-epub-{VERSION}-android-arm64.apk` | ✅ |

## 🪟 Windows

### Instalador

1. Descarga `pdf-epub-{VERSION}-windows-x64-instalador.exe` y [compruébalo](#-comprobar-que-la-descarga-es-auténtica).
2. Ábrelo. Se instala solo para tu usuario, **sin permisos de administrador**, en `%LOCALAPPDATA%\Programs\pdf-epub`.
3. Elige el idioma (castellano, català o English): es también el idioma de la app.

Crea el acceso directo «pdf→epub» en el menú Inicio (el del escritorio es opcional) y añade «pdf->epub» al menú contextual del Explorador (PDF y carpetas, con «Solo esta carpeta» y «Con subcarpetas»; en Windows 11, dentro de «Mostrar más opciones») y a «Abrir con». También deja la herramienta de línea de órdenes `pdf-epub.exe` en la carpeta de instalación.

> [!WARNING]
> Windows SmartScreen puede avisar de que el instalador «no es de uso común», porque no está firmado con un certificado comercial. Comprueba antes la descarga con la suma y la firma (más abajo). Si coincide, pulsa «Más información › Ejecutar de todas formas».

**Desinstalar:** Configuración › Aplicaciones › «Conversor PDF a EPUB» › Desinstalar. Quita el menú contextual y «Abrir con». Tu configuración se conserva en `%APPDATA%\pdf-epub`; borra esa carpeta si también quieres eliminarla.

### Portable

Descomprime `pdf-epub-{VERSION}-windows-x64-portable.zip` donde quieras y abre `pdf-epub-app.exe`. El menú contextual viene desactivado (puedes activarlo en Configuración). No se actualiza solo: la app te avisa cuando hay una versión nueva.

**Quitar:** en Configuración desactiva el menú contextual y borra la carpeta.

## 🐧 Linux

La herramienta de línea de órdenes `pdf-epub` también se instala con el `.deb` y el `.rpm` (queda en el `PATH`).

### Ubuntu, Debian, Linux Mint… (.deb)

```bash
sudo apt install ./pdf-epub_{VERSION}_amd64.deb
```

Desinstalar: `sudo apt remove pdf-epub`. Para actualizar desde la app, te pide la contraseña del sistema.

### Fedora, AlmaLinux, Rocky, RHEL, openSUSE (.rpm)

```bash
# Fedora, AlmaLinux, Rocky, RHEL
sudo dnf install ./pdf-epub-{VERSION}-1.x86_64.rpm

# openSUSE
sudo zypper install --allow-unsigned-rpm ./pdf-epub-{VERSION}-1.x86_64.rpm
```

Desinstalar: `sudo dnf remove pdf-epub` o `sudo zypper remove pdf-epub`. Se actualiza desde la app.

### AppImage

Sirve en cualquier distribución con glibc 2.34 o posterior y no necesita `libfuse2`. El formato es [AppImage](https://github.com/AppImage/appimagetool).

```bash
chmod +x pdf-epub-{VERSION}-x86_64.AppImage
./pdf-epub-{VERSION}-x86_64.AppImage
```

La herramienta de línea de órdenes va dentro del mismo archivo:

```bash
./pdf-epub-{VERSION}-x86_64.AppImage pdf-epub libro.pdf
```

Se actualiza solo sustituyendo el archivo. El menú contextual viene desactivado. **Quitar:** si lo activaste, desactívalo antes en Configuración y borra el archivo.

### Comprimido (.tar.gz)

Descomprime `pdf-epub-{VERSION}-linux-x86_64.tar.gz` y ejecuta `pdf-epub/pdf-epub-app`. No se actualiza solo.

## 🤖 Android

1. Descarga `pdf-epub-{VERSION}-android-arm64.apk` (Android 9 o posterior, arm64) y [compruébalo](#-comprobar-que-la-descarga-es-auténtica) si quieres.
2. Ábrelo. Android te pedirá permitir «Instalar apps desconocidas» a tu navegador o gestor de archivos.
3. La primera vez, la app pide «Acceso a todos los archivos» para guardar cada EPUB junto a su PDF. Sin ese permiso, los EPUB van a `Download/pdf-epub/`.

Se actualiza desde la app (se abre el instalador de Android). Se desinstala como cualquier otra app.

## 🔒 Comprobar que la descarga es auténtica

Cada archivo de la Release se puede comprobar de tres maneras, de menos a más garantía. Mejor usar más de una.

| Método | Qué demuestra |
|---|---|
| Suma SHA-256 | Que el archivo no se ha corrompido ni cambiado en la descarga |
| Firma minisign | Que lo firmó la clave del proyecto (no se puede falsificar aunque alguien manipule la Release) |
| Atestación de procedencia | Que lo compiló el flujo de GitHub Actions de este repositorio |

> [!IMPORTANT]
> La propia app comprueba la suma y la firma minisign antes de instalar una actualización. Si no coinciden, no instala nada.

### 1. Suma SHA-256

La Release incluye `SHA256SUMS.txt`. Descárgalo junto al archivo.

```powershell
# Windows (PowerShell): compara el resultado con la línea del archivo en SHA256SUMS.txt
Get-FileHash .\pdf-epub-{VERSION}-windows-x64-instalador.exe -Algorithm SHA256
```

```bash
# Linux: comprueba los archivos que hayas descargado
sha256sum -c SHA256SUMS.txt --ignore-missing
```

### 2. Firma minisign

Cada archivo tiene su `<archivo>.minisig`. Con [minisign](https://github.com/jedisct1/minisign) y la clave pública del proyecto:

```bash
minisign -Vm <archivo> -P RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk
```

Clave pública: `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`

### 3. Atestación de procedencia

Con la [CLI de GitHub](https://github.com/cli/cli) (`gh`):

```bash
gh attestation verify <archivo> -R danimagan/pdf-epub
```

Demuestra que el archivo lo compiló el flujo de GitHub Actions de este repositorio.

### Certificado de firma del APK (para usuarios avanzados)

El APK está firmado con la clave de la app. Puedes ver su huella con `apksigner verify --print-certs` (de [apksigner](https://android.googlesource.com/platform/tools/apksig), incluido en las build-tools del SDK de Android). La huella SHA-256 del certificado tiene que ser:

```text
58:13:33:21:8E:A0:86:78:11:EB:9E:93:C7:CA:6B:DF:3F:74:C6:60:7F:8F:C9:F1:15:3D:B0:37:7E:38:BA:55
```
