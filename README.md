**Castellano** · [Català](README_ca.md) · [English](README_en.md)

[![Versión](https://img.shields.io/github/v/release/danimagan/pdf-epub?label=versi%C3%B3n&color=blue)](https://github.com/danimagan/pdf-epub/releases/latest)
[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-green)](LICENSE)
[![Plataformas: Windows, Linux y Android](https://img.shields.io/badge/plataformas-Windows%20%C2%B7%20Linux%20%C2%B7%20Android-lightgrey)](#-plataformas-y-descargas)
[![Estado de la compilación](https://img.shields.io/github/actions/workflow/status/danimagan/pdf-epub/compilar.yml?label=compilaci%C3%B3n)](https://github.com/danimagan/pdf-epub/actions/workflows/compilar.yml)
[![Estado de las pruebas](https://img.shields.io/github/actions/workflow/status/danimagan/pdf-epub/pruebas.yml?branch=main&label=pruebas)](https://github.com/danimagan/pdf-epub/actions/workflows/pruebas.yml)
[![Hecho con Rust](https://img.shields.io/badge/hecho%20con-Rust-orange)](https://github.com/rust-lang/rust)

# 📖 Conversor PDF a EPUB

**Conversor PDF a EPUB** (**pdf->epub**) convierte PDF a **EPUB 3** en tu propio equipo y **sin conexión**: tus libros no salen nunca de él. Arrastras un PDF, varios o una carpeta, y cada EPUB aparece junto a su PDF, con el mismo nombre y sin preguntas. Funciona en **Windows, Linux y Android**, con libros en **castellano, catalán e inglés** (la app también está en esos tres idiomas). Lee con **OCR** los PDF escaneados, conserva las **notas al pie**, el **índice** y la **portada**, y los EPUB que genera pasan [EPUBCheck](https://github.com/w3c/epubcheck), el validador oficial, sin errores ni avisos.

![Pantalla de inicio de Conversor PDF a EPUB](docs/capturas/es/escritorio-inicio.png)

## ✨ Qué hace

- **Sin preguntas y sin conexión.** Un PDF, varios o una carpeta (con sus subcarpetas, si quieres). El EPUB se guarda junto al PDF y con su nombre: `Mi libro.pdf` → `Mi libro.epub`. Convertir no usa internet nunca.
- **Libros en tres idiomas.** Detecta si el PDF está en castellano, catalán o inglés (o lo fijas en Configuración). El idioma va a los metadatos del EPUB, decide cómo se unen las palabras partidas con guion (en catalán, también la ela geminada: `col·lecció`) y es el de los textos que la app añade al libro (Índice, Portada, Página…), que no tienen por qué coincidir con el de la interfaz.
- **Un EPUB como el de una tienda.** Portada; índice navegable con niveles, que sale de los marcadores del PDF o, si no hay, de los títulos detectados; capítulos cortados en su sitio; párrafos que fluyen, también de una página a la siguiente; cursivas y negritas; imágenes donde estaban; cabeceras, pies y números de página fuera; **notas al pie emergentes**; y una lista con los números de página del original (*page-list*), para los lectores que la muestran.
- **OCR de páginas escaneadas, sin conexión.** Usa los modelos [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny sobre [ONNX Runtime](https://github.com/microsoft/onnxruntime), y solo los carga si hay páginas escaneadas. Si el OCR no está seguro de bastantes palabras, el resumen marca el libro como «Con OCR, revisar».
- **Cómics, revistas y mapas.** Si el PDF casi no tiene texto y no es un libro escaneado, o lo eliges tú, cada página va como imagen (maquetación fija). Dentro de un libro de texto, las láminas, las tablas y los dibujos vectoriales van como imagen para que no se descompongan.
- **Cómoda.** Una sola ventana con cola (lo que sueltas mientras convierte se añade), progreso, Cancelar al momento y resumen con tarjetas; menú contextual del explorador de archivos; «Abrir con» y «Compartir» en Android; modo en segundo plano; tema claro u oscuro; tamaño del texto del sistema; manejo con teclado y lectores de pantalla.
- **Rápida y ligera.** La orden de terminal pesa unos 2,4 MB y un libro de texto de cientos de páginas se convierte en pocos segundos.
- **Se actualiza con garantías.** Busca versiones nuevas como mucho una vez al día y solo instala una si coinciden su suma SHA-256 y su firma [minisign](https://github.com/jedisct1/minisign).

> [!NOTE]
> Esta app no traduce: el EPUB sale en el idioma del PDF. Tampoco abre PDF que piden contraseña para abrirse (quedan como «Protegido» y no pregunta nada); los que solo tienen restricciones de propietario (no imprimir, no copiar) sí se convierten.

## 📸 Capturas

| Convirtiendo | Resumen (tema oscuro) |
|---|---|
| <img src="docs/capturas/es/escritorio-convirtiendo.png" width="380" alt="Pantalla Convirtiendo: lista de archivos con su progreso, el OCR de uno de ellos y el total"> | <img src="docs/capturas/es/escritorio-resumen.png" width="380" alt="Pantalla Terminado: tarjetas por estado y lista de EPUB creados"> |

<details>
<summary>Configuración y Android</summary>

| Configuración | Android: inicio | Android: resumen (tema oscuro) |
|---|---|---|
| <img src="docs/capturas/es/escritorio-configuracion.png" width="300" alt="Pantalla de Configuración con el modo de conversión, el OCR y el idioma de los libros"> | <img src="docs/capturas/es/android-inicio.png" width="200" alt="Pantalla de inicio en Android"> | <img src="docs/capturas/es/android-resumen.png" width="200" alt="Pantalla de resumen en Android"> |

</details>

## 💻 Plataformas y descargas

Descarga la última versión desde [Releases](https://github.com/danimagan/pdf-epub/releases/latest).

| Sistema | Qué descargar | Se actualiza solo desde la app |
|---|---|---|
| Windows 10/11 (x64), lo más cómodo | `pdf-epub-<versión>-windows-x64-instalador.exe` | ✅ |
| Windows 10/11 (x64), sin instalar | `pdf-epub-<versión>-windows-x64-portable.zip` | ❌ (te avisa de que hay versión nueva) |
| Ubuntu 22.04+, Debian 12+, Linux Mint… | `pdf-epub_<versión>_amd64.deb` | ✅ |
| Fedora, AlmaLinux/Rocky/RHEL 9+, openSUSE | `pdf-epub-<versión>-1.x86_64.rpm` | ✅ |
| Cualquier Linux x86_64 con glibc 2.34+ ([AppImage](https://github.com/AppImage/appimagetool)) | `pdf-epub-<versión>-x86_64.AppImage` | ✅ (sustituye el archivo) |
| Linux x86_64, sin instalar | `pdf-epub-<versión>-linux-x86_64.tar.gz` | ❌ |
| Android 9+ (arm64) | `pdf-epub-<versión>-android-arm64.apk` | ✅ |

Cada Release trae, con los nombres de los archivos de esa versión ya escritos, las instrucciones para instalar, desinstalar y comprobar la descarga: **`INSTALAR-<versión>.md`** (castellano), `INSTALAR-<versión>_ca.md` y `INSTALAR-<versión>_en.md`, y lo mismo en `.txt` para abrirlo con el Bloc de notas. La plantilla está en [`INSTALAR.md`](packaging/instalar/INSTALAR.md).

> [!WARNING]
> **Windows SmartScreen** puede avisar de que el instalador «no es de uso común», porque no está firmado con un certificado comercial de código. Antes de abrirlo, [comprueba la descarga](#-comprobar-la-descarga). Si coincide, pulsa «Más información › Ejecutar de todas formas».

## 🚀 Uso

### La ventana

1. Abre **Conversor PDF a EPUB** y suelta PDF o carpetas en la ventana, o pulsa «Elegir PDF…» o «Elegir carpeta…» (`Ctrl+O` y `Ctrl+Mayús+O`).
2. Empieza solo. La pantalla *Convirtiendo* muestra cada archivo con su fase («OCR · página 23 de 40», «Escribiendo el EPUB…») y el total. Si sueltas más PDF, se añaden a la cola. **Cancelar** para al momento y no deja archivos a medias.
3. El *Resumen* agrupa el resultado en tarjetas; al pulsar una, se ven solo esos archivos. Desde él puedes abrir cada EPUB, abrir la carpeta, copiar el resumen o volver a Inicio.

Otros atajos: `Ctrl+,` abre Configuración y `Esc` vuelve atrás.

| Estado | Significado |
|---|---|
| 🟢 **Convertido** | El EPUB se ha creado ahora |
| 🟢 **Ya existía** | Ya había un `.epub` con ese nombre y no se ha tocado (según Configuración) |
| 🟠 **Con OCR, revisar** | El OCR no está seguro de bastantes palabras: el texto puede tener errores |
| 🟠 **Como imágenes** | Se ha convertido en páginas-imagen (cómic, revista o escaneado sin texto fiable) |
| 🔴 **Protegido** | El PDF pide contraseña para abrirse: no se convierte |
| 🔴 **Error** | Está dañado, no es un PDF o no se puede escribir en la carpeta; el motivo se ve en la fila |

### Menú contextual y «Abrir con»

Convertir sin abrir antes la app:

| Sistema | Cómo |
|---|---|
| Windows | Botón derecho en un PDF: «pdf->epub». En una carpeta, el fondo de una carpeta o una unidad: «pdf->epub › Solo esta carpeta» o «Con subcarpetas». En Windows 11, dentro de «Mostrar más opciones». También en «Abrir con» de los PDF. Se instala para tu usuario, sin permisos de administrador. |
| Linux | «Abrir con» y el lanzador del menú de aplicaciones. En [Nautilus](https://gitlab.gnome.org/GNOME/nautilus), un submenú «pdf->epub» con «Convertir» y «Convertir · Con subcarpetas»; en [Nemo](https://github.com/linuxmint/nemo) y [Dolphin](https://invent.kde.org/system/dolphin) (KDE 5 y 6), las acciones equivalentes. |
| Android | «pdf->epub» aparece en «Abrir con» al pulsar un PDF y en «Compartir» (uno o varios PDF desde cualquier app). Una notificación con barra de progreso y «Cancelar» acompaña la conversión, y la final abre el EPUB. |

La opción *Al usar «pdf->epub» desde fuera de la app* decide qué pasa: **Mostrar la ventana** (por defecto) o **En segundo plano**: un icono junto al reloj muestra el progreso (con un menú «Mostrar la ventana» y «Cancelar»), un aviso del sistema dice cuándo termina y la app se cierra sola a los 30 segundos si no abres la ventana. En un escritorio sin bandeja (GNOME sin la extensión AppIndicator) no hay icono, pero sí el aviso. En Android, en segundo plano solo se ven las notificaciones.

El menú contextual viene **activado** con el instalador, el `.deb` y el `.rpm`, y **desactivado** en la versión portable, el [AppImage](https://github.com/AppImage/appimagetool) y el `.tar.gz` (esos no tocan tu sistema sin que lo pidas); se cambia en Configuración.

En Android, el EPUB se guarda junto al PDF si das a la app el permiso «Acceso a todos los archivos» (te lo pide la primera vez). Sin él, va a `Download/pdf-epub/`. Para convertir una carpeta hace falta ese permiso.

### Línea de órdenes

El mismo núcleo, sin ventana, para scripts y pruebas: `pdf-epub [opciones] <archivo.pdf | carpeta>...`.

```bash
pdf-epub libro.pdf                        # libro.epub, junto al PDF
pdf-epub ~/Libros                         # todos los PDF de la carpeta y sus subcarpetas
pdf-epub --simulacion ~/Libros            # dice qué haría, sin escribir nada
pdf-epub --modo paginas comic.pdf         # páginas como imagen
pdf-epub --idioma ca --sustituir llibre.pdf
```

| Opción | Qué hace |
|---|---|
| `--modo <auto\|texto\|paginas>` | Texto adaptable o páginas como imagen (por defecto, `auto`: decide por documento) |
| `--sustituir` / `--numerar` | Si el `.epub` ya existe: lo sustituye, o crea `nombre (2).epub` (por defecto se deja como está) |
| `--sin-subcarpetas` | En las carpetas, no entra en las subcarpetas |
| `--sin-imagenes` | Quita las imágenes (EPUB más ligero) |
| `--sin-portada` | No pone portada |
| `--con-cabeceras` | No quita cabeceras, pies ni números de página |
| `--imagenes-px <n>` | Lado mayor de las imágenes (por defecto 1200; `0` = original) |
| `--estilo <clasico\|moderno>` | Estilo del texto |
| `--idioma <es\|ca\|en>` | Idioma de los libros (por defecto se detecta) |
| `--sin-ocr` | No pasa por el OCR las páginas escaneadas (van como imagen) |
| `--ocr-todas` | Pasa por el OCR todas las páginas, aunque tengan texto |
| `--notas-al-final` | Notas al pie como enlaces normales, sin ventanita emergente |
| `--ocr <carpeta>` / `--pdfium <carpeta>` | Dónde están el OCR y la biblioteca [PDFium](https://pdfium.googlesource.com/pdfium/) (por defecto, junto al ejecutable) |
| `--simulacion` | Dice qué haría, sin escribir nada |
| `-h`, `--help` · `-V`, `--version` | Ayuda y versión |

Termina con código 0 si todo va bien, 1 si algún archivo falla y 2 si las opciones no son válidas. Dónde está la orden:

| Instalación | Orden |
|---|---|
| `.deb`, `.rpm` | `pdf-epub` (en el `PATH`) |
| Instalador de Windows | `pdf-epub.exe`, en la carpeta de instalación |
| [AppImage](https://github.com/AppImage/appimagetool) | `./pdf-epub-<versión>-x86_64.AppImage pdf-epub libro.pdf` |
| `.tar.gz`, portable de Windows | `pdf-epub` (`pdf-epub.exe`), dentro de la carpeta descomprimida |

## 🔧 Configuración

Todo se guarda al momento y se aplica en la siguiente conversión. Nunca se pregunta nada durante una conversión. Se guarda en `config.toml`: `%APPDATA%\pdf-epub` en Windows y `~/.config/pdf-epub` en Linux (respeta `XDG_CONFIG_HOME`).

| Opción | Valores | Por defecto |
|---|---|---|
| Modo de conversión | Automático · Texto fluido (libro) · Páginas como imagen | Automático |
| OCR (reconocer texto) | Solo en páginas sin texto · Nunca · Siempre | Solo en páginas sin texto |
| Idioma de los libros | Automático · Castellano · Català · English | Automático |
| Incluir las imágenes | Sí / No (sin ellas, el EPUB es solo texto) | Sí |
| Calidad de las imágenes | Alta (1600 px) · Equilibrada (1200 px) · Ligera (800 px) · Original | Equilibrada |
| Portada | Sí (la primera página del PDF) / No | Sí |
| Quitar cabeceras, pies y números de página | Sí / No | Sí |
| Notas al pie emergentes | Sí / No | Sí |
| Estilo del texto | Clásico (justificado) · Moderno (sin sangría) | Clásico |
| Si el EPUB ya existe | Dejarlo como está · Sustituirlo · Crear «Libro (2).epub» | Dejarlo como está |
| Incluir subcarpetas | Sí / No | Sí |
| Al terminar, abrir la carpeta | Sí / No | No |
| «pdf->epub» en el menú contextual (escritorio) | Sí / No | Sí con el instalador, el `.deb` y el `.rpm`; No en el resto |
| Al usar «pdf->epub» desde fuera de la app | Mostrar la ventana · En segundo plano | Mostrar la ventana |
| Idioma de la app | El del sistema · Español · Català · English | El del sistema (si no es ninguno de los tres, castellano) |
| Tema | El del sistema · Claro · Oscuro | El del sistema |
| Tamaño del texto | El del sistema · Personalizado (del 80 al 225 %) | El del sistema |
| Buscar actualizaciones al abrir | Sí / No | Sí |

## 🔒 Privacidad

- **Convertir no usa la red nunca.** Funciona igual en modo avión. Tus PDF y tus EPUB no salen de tu equipo.
- **La red solo se usa para buscar actualizaciones**, como mucho una vez al día y solo si *Buscar actualizaciones al abrir* está activado (el botón «Buscar ahora» funciona aunque no lo esté). La búsqueda es una petición a la API de GitHub para saber cuál es la última versión publicada: no envía nada tuyo (como en cualquier petición web, GitHub ve tu dirección IP y el nombre de la app, `pdf-epub/<versión>`). Si hay una versión nueva, te avisa; no se descarga ni se instala nada hasta que pulsas «Actualizar».
- Sin telemetría, sin cuentas y sin anuncios.
- Para que haya una sola ventana, las instancias de la app se hablan por una conexión local (`127.0.0.1`) protegida con una clave aleatoria que solo puede leer tu usuario.

## ✅ Comprobar la descarga

Cada archivo de la Release se puede comprobar de tres maneras, de menos a más garantía. Mejor usar más de una.

| Método | Qué demuestra |
|---|---|
| Suma SHA-256 | Que el archivo no se ha corrompido ni cambiado en la descarga |
| Firma [minisign](https://github.com/jedisct1/minisign) | Que lo firmó la clave del proyecto (no se puede falsificar aunque alguien manipule la Release) |
| Atestación de procedencia | Que lo compiló el flujo de GitHub Actions de este repositorio |

> [!IMPORTANT]
> La propia app comprueba la suma y la firma [minisign](https://github.com/jedisct1/minisign) antes de instalar una actualización. Si no coinciden, no instala nada.

**1. Suma SHA-256.** La Release incluye `SHA256SUMS.txt`: descárgalo junto al archivo.

```powershell
# Windows (PowerShell): compara el resultado con la línea del archivo en SHA256SUMS.txt
Get-FileHash .\pdf-epub-<versión>-windows-x64-instalador.exe -Algorithm SHA256
```

```bash
# Linux: comprueba los archivos que hayas descargado
sha256sum -c SHA256SUMS.txt --ignore-missing
```

**2. Firma [minisign](https://github.com/jedisct1/minisign).** Cada archivo tiene su `<archivo>.minisig`. Con [minisign](https://github.com/jedisct1/minisign) y la clave pública del proyecto:

```bash
minisign -Vm <archivo> -P RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk
```

Clave pública: `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`

**3. Atestación de procedencia.** Con la [CLI de GitHub](https://github.com/cli/cli) (`gh`):

```bash
gh attestation verify <archivo> -R danimagan/pdf-epub
```

**Certificado del APK (para usuarios avanzados).** El APK está firmado con la clave de la app. Con `apksigner verify --print-certs` (de [apksigner](https://android.googlesource.com/platform/tools/apksig), incluido en las build-tools del SDK de Android), la huella SHA-256 del certificado tiene que ser:

```text
58:13:33:21:8E:A0:86:78:11:EB:9E:93:C7:CA:6B:DF:3F:74:C6:60:7F:8F:C9:F1:15:3D:B0:37:7E:38:BA:55
```

Para informar de un problema de seguridad, mira [SECURITY.md](SECURITY.md).

## 🧰 Desarrollo

El proyecto es un *workspace* de [Cargo](https://github.com/rust-lang/cargo) en [Rust](https://github.com/rust-lang/rust): `crates/nucleo` (la conversión, sin interfaz ni red), `crates/cli` (la orden `pdf-epub`) y `crates/app` (la interfaz con [Slint](https://github.com/slint-ui/slint) para Windows, Linux y Android). Para compilar en Linux:

```bash
herramientas/recursos.sh linux-x64     # descarga PDFium, ONNX Runtime y los modelos del OCR, con su SHA-256
PDF_EPUB_COPIAR=1 herramientas/recursos.sh linux-x64   # ...y los copia a target/release para desarrollar
cargo build --release -p pdf-epub-app -p pdf-epub
```

La arquitectura, el proceso de conversión, cómo se empaqueta cada plataforma, las pruebas y las decisiones de diseño están en [docs/NOTAS-TECNICAS.md](docs/NOTAS-TECNICAS.md). Los cambios de cada versión, en [CHANGELOG.md](CHANGELOG.md).

## 🙏 Créditos y bibliotecas de terceros

Conversor PDF a EPUB se apoya en el trabajo de otros. La pantalla «Acerca de» de la app los recoge también, con [Slint](https://github.com/slint-ui/slint) (`AboutSlint`), que lo exige su licencia *royalty-free*.

| Componente | Para qué sirve | Licencia |
|---|---|---|
| [PDFium](https://pdfium.googlesource.com/pdfium/), en las compilaciones de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) | Leer los PDF: texto con su estilo, imágenes, marcadores y metadatos | BSD de 3 cláusulas |
| [pdfium-render](https://github.com/ajrcarey/pdfium-render) | Enlace de [Rust](https://github.com/rust-lang/rust) con [PDFium](https://pdfium.googlesource.com/pdfium/) | MIT o Apache-2.0 |
| [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) (modelos [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny) | Reconocer el texto de las páginas escaneadas | Apache-2.0 |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | Ejecutar los modelos del OCR | MIT |
| [ort](https://github.com/pykeio/ort) | Enlace de [Rust](https://github.com/rust-lang/rust) con [ONNX Runtime](https://github.com/microsoft/onnxruntime) | MIT o Apache-2.0 |
| [Slint](https://github.com/slint-ui/slint) | Interfaz gráfica | Licencia *royalty-free* de [Slint](https://github.com/slint-ui/slint) |
| [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) | Iconos en Windows y Linux | MIT |
| [Material Symbols](https://github.com/google/material-design-icons) | Iconos en Android | Apache-2.0 |
| [winit](https://github.com/rust-windowing/winit) y [FemtoVG](https://github.com/femtovg/femtovg) | Ventana y dibujo de la interfaz (los usa [Slint](https://github.com/slint-ui/slint)) | Apache-2.0; MIT o Apache-2.0 |
| [image](https://github.com/image-rs/image) y [zip](https://github.com/zip-rs/zip2) | Imágenes del EPUB y su archivo ZIP | MIT o Apache-2.0; MIT |
| [ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls), [ring](https://github.com/briansmith/ring) y [webpki-roots](https://github.com/rustls/webpki-roots) | Conexión HTTPS para buscar actualizaciones | MIT o Apache-2.0; Apache-2.0, ISC o MIT; ISC y Apache-2.0; CDLA-Permissive-2.0 |
| [sha2](https://github.com/RustCrypto/hashes) y [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) | Comprobar la suma y la firma de las actualizaciones | MIT o Apache-2.0; MIT |
| [serde_json](https://github.com/serde-rs/json) | Leer la respuesta de GitHub | MIT o Apache-2.0 |
| [rfd](https://github.com/PolyMeilex/rfd), [arboard](https://github.com/1Password/arboard) y [sys-locale](https://github.com/1Password/sys-locale) | Diálogos de archivos, portapapeles e idioma del sistema (escritorio) | MIT; MIT o Apache-2.0; MIT o Apache-2.0 |
| [zbus](https://github.com/z-galaxy/zbus) y [ksni](https://github.com/iovxw/ksni) | Avisos del sistema e icono junto al reloj en Linux | MIT; Unlicense |
| [windows-sys](https://github.com/microsoft/windows-rs) | Registro, `AssocQueryStringW` y globo del icono en Windows | MIT o Apache-2.0 |
| [jni](https://github.com/jni-rs/jni-rs) | Hablar con la parte en [Java](https://github.com/openjdk/jdk) de Android | MIT o Apache-2.0 |

Para validar los EPUB en las pruebas se usa [EPUBCheck](https://github.com/w3c/epubcheck) (BSD de 3 cláusulas); no va dentro de la app. Las herramientas con las que se empaqueta y se publica están en las [notas técnicas](docs/NOTAS-TECNICAS.md#-cómo-se-construye-cada-plataforma).

## 📄 Licencia

[MIT](LICENSE) © 2026 danimagan. Las bibliotecas de terceros mantienen sus propias licencias (tabla anterior).
