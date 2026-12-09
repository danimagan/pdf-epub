[Castellano](README.md) · **Català** · [English](README_en.md)

[![Versió](https://img.shields.io/github/v/release/danimagan/pdf-epub?label=versi%C3%B3&color=blue)](https://github.com/danimagan/pdf-epub/releases/latest)
[![Llicència: MIT](https://img.shields.io/badge/llic%C3%A8ncia-MIT-green)](LICENSE)
[![Plataformes: Windows, Linux i Android](https://img.shields.io/badge/plataformes-Windows%20%C2%B7%20Linux%20%C2%B7%20Android-lightgrey)](#-plataformes-i-baixades)
[![Estat de la compilació](https://img.shields.io/github/actions/workflow/status/danimagan/pdf-epub/compilar.yml?label=compilaci%C3%B3)](https://github.com/danimagan/pdf-epub/actions/workflows/compilar.yml)
[![Estat de les proves](https://img.shields.io/github/actions/workflow/status/danimagan/pdf-epub/pruebas.yml?branch=main&label=proves)](https://github.com/danimagan/pdf-epub/actions/workflows/pruebas.yml)
[![Fet amb Rust](https://img.shields.io/badge/fet%20amb-Rust-orange)](https://github.com/rust-lang/rust)

# 📖 Conversor PDF a EPUB

**Conversor PDF a EPUB** (**pdf->epub**) converteix PDF a **EPUB 3** al teu propi equip i **sense connexió**: els teus llibres no en surten mai. Arrossegues un PDF, diversos o una carpeta, i cada EPUB apareix al costat del seu PDF, amb el mateix nom i sense preguntes. Funciona a **Windows, Linux i Android**, amb llibres en **castellà, català i anglès** (l'aplicació també està en aquests tres idiomes). Llegeix amb **OCR** els PDF escanejats, conserva les **notes al peu**, l'**índex** i la **coberta**, i els EPUB que genera passen [EPUBCheck](https://github.com/w3c/epubcheck), el validador oficial, sense errors ni avisos.

![Pantalla d'inici de Conversor PDF a EPUB](docs/capturas/ca/escritorio-inicio.png)

## ✨ Què fa

- **Sense preguntes i sense connexió.** Un PDF, diversos o una carpeta (amb les seves subcarpetes, si vols). L'EPUB es desa al costat del PDF i amb el seu nom: `El meu llibre.pdf` → `El meu llibre.epub`. Convertir no fa servir mai internet.
- **Llibres en tres idiomes.** Detecta si el PDF està en castellà, català o anglès (o el fixes a Configuració). L'idioma va a les metadades de l'EPUB, decideix com s'uneixen les paraules partides amb guionet (en català, també la ela geminada: `col·lecció`) i és el dels textos que l'aplicació afegeix al llibre (Índex, Coberta, Pàgina…), que no han de coincidir amb els de la interfície.
- **Un EPUB com el d'una botiga.** Coberta; índex navegable amb nivells, que surt dels marcadors del PDF o, si no n'hi ha, dels títols detectats; capítols tallats al seu lloc; paràgrafs que flueixen, també d'una pàgina a la següent; cursives i negretes; imatges on eren; capçaleres, peus i números de pàgina fora; **notes al peu emergents**; i una llista amb els números de pàgina de l'original (*page-list*), per als lectors que la mostren.
- **OCR de pàgines escanejades, sense connexió.** Fa servir els models [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny sobre [ONNX Runtime](https://github.com/microsoft/onnxruntime), i només els carrega si hi ha pàgines escanejades. Si l'OCR no està segur de moltes paraules, el resum marca el llibre com a «Amb OCR, cal revisar».
- **Còmics, revistes i mapes.** Si el PDF gairebé no té text i no és un llibre escanejat, o ho tries tu, cada pàgina va com a imatge (maquetació fixa). Dins d'un llibre de text, les làmines, les taules i els dibuixos vectorials van com a imatge perquè no es desfacin.
- **Còmoda.** Una sola finestra amb cua (el que deixes anar mentre converteix s'afegeix), progrés, Cancel·la a l'instant i resum amb targetes; menú contextual de l'explorador de fitxers; «Obre amb» i «Comparteix» a Android; mode en segon pla; tema clar o fosc; mida del text del sistema; ús amb teclat i amb lectors de pantalla.
- **Ràpida i lleugera.** L'ordre de terminal pesa uns 2,4 MB i un llibre de text de centenars de pàgines es converteix en pocs segons.
- **S'actualitza amb garanties.** Cerca versions noves com a molt una vegada al dia i només n'instal·la una si coincideixen la seva suma SHA-256 i la seva signatura [minisign](https://github.com/jedisct1/minisign).

> [!NOTE]
> Aquesta aplicació no tradueix: l'EPUB surt en l'idioma del PDF. Tampoc obre PDF que demanen contrasenya per obrir-se (queden com a «Protegit» i no pregunta res); els que només tenen restriccions de propietari (no imprimir, no copiar) sí que es converteixen.

## 📸 Captures

| Convertint | Resum (tema fosc) |
|---|---|
| <img src="docs/capturas/ca/escritorio-convirtiendo.png" width="380" alt="Pantalla Convertint: llista de fitxers amb el seu progrés, l'OCR d'un d'ells i el total"> | <img src="docs/capturas/ca/escritorio-resumen.png" width="380" alt="Pantalla Acabat: targetes per estat i llista dels EPUB creats"> |

<details>
<summary>Configuració i Android</summary>

| Configuració | Android: inici | Android: resum (tema fosc) |
|---|---|---|
| <img src="docs/capturas/ca/escritorio-configuracion.png" width="300" alt="Pantalla de Configuració amb el mode de conversió, l'OCR i l'idioma dels llibres"> | <img src="docs/capturas/ca/android-inicio.png" width="200" alt="Pantalla d'inici a Android"> | <img src="docs/capturas/ca/android-resumen.png" width="200" alt="Pantalla de resum a Android"> |

</details>

## 💻 Plataformes i baixades

Baixa l'última versió des de [Releases](https://github.com/danimagan/pdf-epub/releases/latest).

| Sistema | Què baixar | S'actualitza sol des de l'aplicació |
|---|---|---|
| Windows 10/11 (x64), el més còmode | `pdf-epub-<versió>-windows-x64-instalador.exe` | ✅ |
| Windows 10/11 (x64), sense instal·lar | `pdf-epub-<versió>-windows-x64-portable.zip` | ❌ (t'avisa que hi ha una versió nova) |
| Ubuntu 22.04+, Debian 12+, Linux Mint… | `pdf-epub_<versió>_amd64.deb` | ✅ |
| Fedora, AlmaLinux/Rocky/RHEL 9+, openSUSE | `pdf-epub-<versió>-1.x86_64.rpm` | ✅ |
| Qualsevol Linux x86_64 amb glibc 2.34+ ([AppImage](https://github.com/AppImage/appimagetool)) | `pdf-epub-<versió>-x86_64.AppImage` | ✅ (substitueix el fitxer) |
| Linux x86_64, sense instal·lar | `pdf-epub-<versió>-linux-x86_64.tar.gz` | ❌ |
| Android 9+ (arm64) | `pdf-epub-<versió>-android-arm64.apk` | ✅ |

Cada Release porta, amb els noms dels fitxers d'aquella versió ja escrits, les instruccions per instal·lar, desinstal·lar i comprovar la baixada: **`INSTALAR-<versió>.md`** (castellà), `INSTALAR-<versió>_ca.md` (català) i `INSTALAR-<versió>_en.md` (anglès), i el mateix en `.txt` per obrir-lo amb el Bloc de notes. La plantilla és a [`INSTALAR_ca.md`](packaging/instalar/INSTALAR_ca.md).

> [!WARNING]
> **Windows SmartScreen** pot avisar que l'instal·lador «no és d'ús comú», perquè no està signat amb un certificat comercial de codi. Abans d'obrir-lo, [comprova la baixada](#-comprovar-la-baixada). Si coincideix, prem «Més informació › Executa igualment».

## 🚀 Ús

### La finestra

1. Obre **Conversor PDF a EPUB** i deixa anar PDF o carpetes a la finestra, o prem «Tria PDF…» o «Tria carpeta…» (`Ctrl+O` i `Ctrl+Maj+O`).
2. Comença sol. La pantalla *Convertint* mostra cada fitxer amb la seva fase («OCR · pàgina 23 de 40», «Escrivint l'EPUB…») i el total. Si deixes anar més PDF, s'afegeixen a la cua. **Cancel·la** s'atura a l'instant i no deixa fitxers a mitges.
3. El *Resum* agrupa el resultat en targetes; en prémer-ne una, només es veuen aquells fitxers. Des d'allà pots obrir cada EPUB, obrir la carpeta, copiar el resum o tornar a Inici.

Altres dreceres: `Ctrl+,` obre Configuració i `Esc` torna enrere.

| Estat | Significat |
|---|---|
| 🟢 **Convertit** | L'EPUB s'ha creat ara |
| 🟢 **Ja existia** | Ja hi havia un `.epub` amb aquest nom i no s'ha tocat (segons Configuració) |
| 🟠 **Amb OCR, cal revisar** | L'OCR no està segur de moltes paraules: el text pot tenir errors |
| 🟠 **Com a imatges** | S'ha convertit en pàgines-imatge (còmic, revista o escanejat sense text fiable) |
| 🔴 **Protegit** | El PDF demana contrasenya per obrir-se: no es converteix |
| 🔴 **Error** | Està malmès, no és un PDF o no es pot escriure a la carpeta; el motiu es veu a la fila |

### Menú contextual i «Obre amb»

Convertir sense obrir abans l'aplicació:

| Sistema | Com |
|---|---|
| Windows | Botó dret en un PDF: «pdf->epub». En una carpeta, el fons d'una carpeta o una unitat: «pdf->epub › Només aquesta carpeta» o «Amb subcarpetes». A Windows 11, dins de «Mostra més opcions». També a «Obre amb» dels PDF. S'instal·la per al teu usuari, sense permisos d'administrador. |
| Linux | «Obre amb» i el llançador del menú d'aplicacions. A [Nautilus](https://gitlab.gnome.org/GNOME/nautilus), un submenú «pdf->epub» amb «Convertir» i «Convertir · Amb subcarpetes»; a [Nemo](https://github.com/linuxmint/nemo) i [Dolphin](https://invent.kde.org/system/dolphin) (KDE 5 i 6), les accions equivalents. |
| Android | «pdf->epub» apareix a «Obre amb» en prémer un PDF i a «Comparteix» (un o diversos PDF des de qualsevol aplicació). Una notificació amb barra de progrés i «Cancel·la» acompanya la conversió, i la final obre l'EPUB. |

L'opció *En fer servir «pdf->epub» des de fora de l'app* decideix què passa: **Mostra la finestra** (per defecte) o **En segon pla**: una icona al costat del rellotge mostra el progrés (amb un menú «Mostra la finestra» i «Cancel·la»), un avís del sistema diu quan acaba i l'aplicació es tanca sola als 30 segons si no obres la finestra. En un escriptori sense safata (GNOME sense l'extensió AppIndicator) no hi ha icona, però sí l'avís. A Android, en segon pla només es veuen les notificacions.

El menú contextual ve **activat** amb l'instal·lador, el `.deb` i l'`.rpm`, i **desactivat** a la versió portàtil, l'[AppImage](https://github.com/AppImage/appimagetool) i el `.tar.gz` (aquests no toquen el teu sistema sense que ho demanis); es canvia a Configuració.

A Android, l'EPUB es desa al costat del PDF si dones a l'aplicació el permís «Accés a tots els fitxers» (te'l demana la primera vegada). Sense aquest permís, va a `Download/pdf-epub/`. Per convertir una carpeta cal aquest permís.

### Línia d'ordres

El mateix nucli, sense finestra, per a scripts i proves: `pdf-epub [opcions] <fitxer.pdf | carpeta>...`.

```bash
pdf-epub llibre.pdf                       # llibre.epub, al costat del PDF
pdf-epub ~/Llibres                        # tots els PDF de la carpeta i les subcarpetes
pdf-epub --simulacion ~/Llibres           # diu què faria, sense escriure res
pdf-epub --modo paginas comic.pdf         # pàgines com a imatge
pdf-epub --idioma ca --sustituir llibre.pdf
```

Els noms de les opcions són en castellà, igual que a la resta de l'eina.

| Opció | Què fa |
|---|---|
| `--modo <auto\|texto\|paginas>` | Text adaptable o pàgines com a imatge (per defecte, `auto`: ho decideix per document) |
| `--sustituir` / `--numerar` | Si l'`.epub` ja existeix: el substitueix, o crea `nom (2).epub` (per defecte es deixa com està) |
| `--sin-subcarpetas` | A les carpetes, no entra a les subcarpetes |
| `--sin-imagenes` | Treu les imatges (EPUB més lleuger) |
| `--sin-portada` | No posa coberta |
| `--con-cabeceras` | No treu capçaleres, peus ni números de pàgina |
| `--imagenes-px <n>` | Costat més llarg de les imatges (per defecte 1200; `0` = original) |
| `--estilo <clasico\|moderno>` | Estil del text |
| `--idioma <es\|ca\|en>` | Idioma dels llibres (per defecte es detecta) |
| `--sin-ocr` | No passa per l'OCR les pàgines escanejades (van com a imatge) |
| `--ocr-todas` | Passa per l'OCR totes les pàgines, encara que tinguin text |
| `--notas-al-final` | Notes al peu com a enllaços normals, sense finestreta emergent |
| `--ocr <carpeta>` / `--pdfium <carpeta>` | On són l'OCR i la biblioteca [PDFium](https://pdfium.googlesource.com/pdfium/) (per defecte, al costat de l'executable) |
| `--simulacion` | Diu què faria, sense escriure res |
| `-h`, `--help` · `-V`, `--version` | Ajuda i versió |

Acaba amb codi 0 si tot va bé, 1 si algun fitxer falla i 2 si les opcions no són vàlides. On és l'ordre:

| Instal·lació | Ordre |
|---|---|
| `.deb`, `.rpm` | `pdf-epub` (al `PATH`) |
| Instal·lador de Windows | `pdf-epub.exe`, a la carpeta d'instal·lació |
| [AppImage](https://github.com/AppImage/appimagetool) | `./pdf-epub-<versió>-x86_64.AppImage pdf-epub llibre.pdf` |
| `.tar.gz`, portàtil de Windows | `pdf-epub` (`pdf-epub.exe`), dins de la carpeta descomprimida |

## 🔧 Configuració

Tot es desa a l'instant i s'aplica en la conversió següent. Mai es pregunta res durant una conversió. Es desa a `config.toml`: `%APPDATA%\pdf-epub` a Windows i `~/.config/pdf-epub` a Linux (respecta `XDG_CONFIG_HOME`).

| Opció | Valors | Per defecte |
|---|---|---|
| Mode de conversió | Automàtic · Text fluid (llibre) · Pàgines com a imatge | Automàtic |
| OCR (reconèixer text) | Només a les pàgines sense text · Mai · Sempre | Només a les pàgines sense text |
| Idioma dels llibres | Automàtic · Castellano · Català · English | Automàtic |
| Inclou les imatges | Sí / No (sense elles, l'EPUB és només text) | Sí |
| Qualitat de les imatges | Alta (1600 px) · Equilibrada (1200 px) · Lleugera (800 px) · Original | Equilibrada |
| Coberta | Sí (la primera pàgina del PDF) / No | Sí |
| Treu les capçaleres, els peus i els números de pàgina | Sí / No | Sí |
| Notes al peu emergents | Sí / No | Sí |
| Estil del text | Clàssic (justificat) · Modern (sense sagnat) | Clàssic |
| Si l'EPUB ja existeix | Deixa'l com està · Substitueix-lo · Crea «Llibre (2).epub» | Deixa'l com està |
| Inclou les subcarpetes | Sí / No | Sí |
| En acabar, obre la carpeta | Sí / No | No |
| «pdf->epub» al menú contextual (escriptori) | Sí / No | Sí amb l'instal·lador, el `.deb` i l'`.rpm`; No en la resta |
| En fer servir «pdf->epub» des de fora de l'app | Mostra la finestra · En segon pla | Mostra la finestra |
| Idioma de l'aplicació | El del sistema · Español · Català · English | El del sistema (si no és cap dels tres, castellà) |
| Tema | El del sistema · Clar · Fosc | El del sistema |
| Mida del text | El del sistema · Personalitzada (del 80 al 225 %) | El del sistema |
| Busca actualitzacions en obrir | Sí / No | Sí |

## 🔒 Privadesa

- **Convertir no fa servir mai la xarxa.** Funciona igual en mode avió. Els teus PDF i els teus EPUB no surten del teu equip.
- **La xarxa només s'usa per cercar actualitzacions**, com a molt una vegada al dia i només si *Busca actualitzacions en obrir* està activat (el botó «Busca ara» funciona encara que no ho estigui). La cerca és una petició a l'API de GitHub per saber quina és l'última versió publicada: no envia res teu (com en qualsevol petició web, GitHub veu la teva adreça IP i el nom de l'aplicació, `pdf-epub/<versió>`). Si hi ha una versió nova, t'avisa; no es baixa ni s'instal·la res fins que prems «Actualitza».
- Sense telemetria, sense comptes i sense anuncis.
- Perquè hi hagi una sola finestra, les instàncies de l'aplicació es parlen per una connexió local (`127.0.0.1`) protegida amb una clau aleatòria que només pot llegir el teu usuari.

## ✅ Comprovar la baixada

Cada fitxer de la Release es pot comprovar de tres maneres, de menys a més garantia. Millor fer-ne servir més d'una.

| Mètode | Què demostra |
|---|---|
| Suma SHA-256 | Que el fitxer no s'ha corromput ni canviat durant la baixada |
| Signatura [minisign](https://github.com/jedisct1/minisign) | Que el va signar la clau del projecte (no es pot falsificar encara que algú manipuli la Release) |
| Atestació de procedència | Que el va compilar el flux de GitHub Actions d'aquest repositori |

> [!IMPORTANT]
> L'aplicació mateixa comprova la suma i la signatura [minisign](https://github.com/jedisct1/minisign) abans d'instal·lar una actualització. Si no coincideixen, no instal·la res.

**1. Suma SHA-256.** La Release inclou `SHA256SUMS.txt`: baixa'l juntament amb el fitxer.

```powershell
# Windows (PowerShell): compara el resultat amb la línia del fitxer a SHA256SUMS.txt
Get-FileHash .\pdf-epub-<versió>-windows-x64-instalador.exe -Algorithm SHA256
```

```bash
# Linux: comprova els fitxers que hagis baixat
sha256sum -c SHA256SUMS.txt --ignore-missing
```

**2. Signatura [minisign](https://github.com/jedisct1/minisign).** Cada fitxer té el seu `<fitxer>.minisig`. Amb [minisign](https://github.com/jedisct1/minisign) i la clau pública del projecte:

```bash
minisign -Vm <fitxer> -P RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk
```

Clau pública: `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`

**3. Atestació de procedència.** Amb la [CLI de GitHub](https://github.com/cli/cli) (`gh`):

```bash
gh attestation verify <fitxer> -R danimagan/pdf-epub
```

**Certificat de l'APK (per a usuaris avançats).** L'APK està signat amb la clau de l'aplicació. Amb `apksigner verify --print-certs` (d'[apksigner](https://android.googlesource.com/platform/tools/apksig), inclòs a les build-tools de l'SDK d'Android), l'empremta SHA-256 del certificat ha de ser:

```text
58:13:33:21:8E:A0:86:78:11:EB:9E:93:C7:CA:6B:DF:3F:74:C6:60:7F:8F:C9:F1:15:3D:B0:37:7E:38:BA:55
```

Per informar d'un problema de seguretat, mira [SECURITY_ca.md](SECURITY_ca.md).

## 🧰 Desenvolupament

El projecte és un *workspace* de [Cargo](https://github.com/rust-lang/cargo) en [Rust](https://github.com/rust-lang/rust): `crates/nucleo` (la conversió, sense interfície ni xarxa), `crates/cli` (l'ordre `pdf-epub`) i `crates/app` (la interfície amb [Slint](https://github.com/slint-ui/slint) per a Windows, Linux i Android). Per compilar a Linux:

```bash
herramientas/recursos.sh linux-x64     # baixa PDFium, ONNX Runtime i els models de l'OCR, amb la seva SHA-256
PDF_EPUB_COPIAR=1 herramientas/recursos.sh linux-x64   # ...i els copia a target/release per desenvolupar
cargo build --release -p pdf-epub-app -p pdf-epub
```

L'arquitectura, el procés de conversió, com s'empaqueta cada plataforma, les proves i les decisions de disseny són a [docs/NOTAS-TECNICAS_ca.md](docs/NOTAS-TECNICAS_ca.md). Els canvis de cada versió, a [CHANGELOG_ca.md](CHANGELOG_ca.md).

## 🙏 Crèdits i biblioteques de tercers

Conversor PDF a EPUB es recolza en la feina d'altres. La pantalla «Quant a» de l'aplicació també els recull, amb [Slint](https://github.com/slint-ui/slint) (`AboutSlint`), perquè ho exigeix la seva llicència *royalty-free*.

| Component | Per a què serveix | Llicència |
|---|---|---|
| [PDFium](https://pdfium.googlesource.com/pdfium/), a les compilacions de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) | Llegir els PDF: text amb el seu estil, imatges, marcadors i metadades | BSD de 3 clàusules |
| [pdfium-render](https://github.com/ajrcarey/pdfium-render) | Enllaç de [Rust](https://github.com/rust-lang/rust) amb [PDFium](https://pdfium.googlesource.com/pdfium/) | MIT o Apache-2.0 |
| [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) (models [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny) | Reconèixer el text de les pàgines escanejades | Apache-2.0 |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | Executar els models de l'OCR | MIT |
| [ort](https://github.com/pykeio/ort) | Enllaç de [Rust](https://github.com/rust-lang/rust) amb [ONNX Runtime](https://github.com/microsoft/onnxruntime) | MIT o Apache-2.0 |
| [Slint](https://github.com/slint-ui/slint) | Interfície gràfica | Llicència *royalty-free* de [Slint](https://github.com/slint-ui/slint) |
| [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons) | Icones a Windows i Linux | MIT |
| [Material Symbols](https://github.com/google/material-design-icons) | Icones a Android | Apache-2.0 |
| [winit](https://github.com/rust-windowing/winit) i [FemtoVG](https://github.com/femtovg/femtovg) | Finestra i dibuix de la interfície (els fa servir [Slint](https://github.com/slint-ui/slint)) | Apache-2.0; MIT o Apache-2.0 |
| [image](https://github.com/image-rs/image) i [zip](https://github.com/zip-rs/zip2) | Imatges de l'EPUB i el seu fitxer ZIP | MIT o Apache-2.0; MIT |
| [ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls), [ring](https://github.com/briansmith/ring) i [webpki-roots](https://github.com/rustls/webpki-roots) | Connexió HTTPS per cercar actualitzacions | MIT o Apache-2.0; Apache-2.0, ISC o MIT; ISC i Apache-2.0; CDLA-Permissive-2.0 |
| [sha2](https://github.com/RustCrypto/hashes) i [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) | Comprovar la suma i la signatura de les actualitzacions | MIT o Apache-2.0; MIT |
| [serde_json](https://github.com/serde-rs/json) | Llegir la resposta de GitHub | MIT o Apache-2.0 |
| [rfd](https://github.com/PolyMeilex/rfd), [arboard](https://github.com/1Password/arboard) i [sys-locale](https://github.com/1Password/sys-locale) | Diàlegs de fitxers, porta-retalls i idioma del sistema (escriptori) | MIT; MIT o Apache-2.0; MIT o Apache-2.0 |
| [zbus](https://github.com/z-galaxy/zbus) i [ksni](https://github.com/iovxw/ksni) | Avisos del sistema i icona al costat del rellotge a Linux | MIT; Unlicense |
| [windows-sys](https://github.com/microsoft/windows-rs) | Registre, `AssocQueryStringW` i globus de la icona a Windows | MIT o Apache-2.0 |
| [jni](https://github.com/jni-rs/jni-rs) | Parlar amb la part en [Java](https://github.com/openjdk/jdk) d'Android | MIT o Apache-2.0 |

Per validar els EPUB a les proves es fa servir [EPUBCheck](https://github.com/w3c/epubcheck) (BSD de 3 clàusules); no va dins de l'aplicació. Les eines amb què s'empaqueta i es publica són a les [notes tècniques](docs/NOTAS-TECNICAS_ca.md#-com-es-construeix-cada-plataforma).

## 📄 Llicència

[MIT](LICENSE) © 2026 danimagan. Les biblioteques de tercers mantenen les seves pròpies llicències (taula anterior).
