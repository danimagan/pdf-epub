[Castellano](NOTAS-TECNICAS.md) · **Català** · [English](NOTAS-TECNICAS_en.md)

# 🧩 Notes tècniques

Com està fet **Conversor PDF a EPUB** (**pdf->epub**) per dins: l'arquitectura, què passa des que s'obre un PDF fins que s'escriu l'EPUB, l'OCR, com es construeix i es prova cada plataforma, l'actualitzador i per què es van prendre les decisions importants. Per fer-lo servir n'hi ha prou amb el [README](../README_ca.md); això és per a qui vulgui entendre el codi o tocar-lo. Si alguna cosa d'aquí no coincideix amb el codi, mana el codi.

> [!NOTE]
> Els noms de mòduls, funcions i opcions del codi són en castellà, igual que els comentaris.

## 🧭 Arquitectura

És un *workspace* de [Cargo](https://github.com/rust-lang/cargo) en [Rust](https://github.com/rust-lang/rust) (edició 2024) amb tres crates:

| Crate | Què és | Dependències pròpies |
|---|---|---|
| `crates/nucleo` | La conversió: PDF → model de llibre → EPUB. **Sense interfície ni xarxa.** Només avisa del que fa amb esdeveniments | [pdfium-render](https://github.com/ajrcarey/pdfium-render), [image](https://github.com/image-rs/image), [zip](https://github.com/zip-rs/zip2) i, amb la característica `ocr` (per defecte), [ort](https://github.com/pykeio/ort) |
| `crates/cli` | L'ordre `pdf-epub`: proves, scripts i depuració | Només `nucleo` |
| `crates/app` | L'aplicació amb interfície de [Slint](https://github.com/slint-ui/slint), la mateixa a Windows, Linux i Android (a Android és la biblioteca `libpdfepub.so`) | `nucleo`; l'actualitzador i el que és propi de cada sistema, més avall |

Com que el nucli no sap res de la interfície, l'ordre, la finestra, el mode en segon pla i Android fan servir exactament el mateix codi de conversió. El seu contracte són tres coses: `Opciones` (el que es demana), `Evento` (`Empieza`, `Pagina`, `Ocr`, `Escribiendo` i `Termina`, per al progrés) i `Estado` (`Convertido` amb els seus `Detalles`, `YaExistia`, `Simulado` o `Fallo`). Cancel·lar és un `AtomicBool` que el nucli mira entre pàgines.

### Nucli (`crates/nucleo/src`)

| Mòdul | Què fa |
|---|---|
| `lib.rs` | `convertir` (un PDF) i `convertir_lote` (fitxers i carpetes): valida, tria el mode, crida la resta i escriu de manera segura. També `expandir` (recorre carpetes) i la detecció de PDF per la seva signatura |
| `pdf.rs` | Lectura amb [PDFium](https://pdfium.googlesource.com/pdfium/): línies de text amb el seu estil i posició, imatges, regions vectorials, marcadors i metadades; renderitzat de pàgines; i el repartiment de les pàgines escanejades a l'OCR |
| `maqueta.rs` | Maquetació: de les línies soltes a paràgrafs, títols, notes, capítols i índex |
| `ocr.rs` | OCR amb els models [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny sobre [ONNX Runtime](https://github.com/microsoft/onnxruntime) |
| `libro.rs` | Model intermedi: capítols, blocs, imatges, notes, coberta i metadades |
| `epub.rs` | Escriptura de l'EPUB 3 de text adaptable |
| `fijo.rs` | Escriptura de l'EPUB de maquetació fixa (cada pàgina, una imatge) |
| `idioma.rs` | Detecció de l'idioma del llibre i textos que s'afegeixen a l'EPUB en cada idioma |

### Aplicació (`crates/app/src`)

| Mòdul | Què fa |
|---|---|
| `escritorio.rs`, `main.rs` | Arrencada a Windows i Linux: arguments (`--menu`, `--subcarpetas`, `--sin-subcarpetas`, `--integrar`, `--quitar-integracion`…), finestra i autoprova |
| `android.rs` | Arrencada a Android: l'activitat de [Slint](https://github.com/slint-ui/slint) i les crides a [Java](https://github.com/openjdk/jdk) per JNI ([jni](https://github.com/jni-rs/jni-rs)) |
| `comun.rs`, `trabajo.rs` | El que fa igual la finestra als tres sistemes: cua, Cancel·la, configuració i resum. `trabajo.rs` té el fil que converteix la cua amb el nucli i envia avisos a la finestra |
| `instancia.rs` | Una sola finestra: la segona instància passa els seus fitxers a la primera |
| `bandeja.rs` | Mode en segon pla: icona al costat del rellotge i avís en acabar |
| `integracion.rs` | Menú contextual, «Obre amb» i llançador de cada sistema |
| `paquete.rs` | Com està instal·lada l'aplicació (instal·lador, portàtil, `.deb`, `.rpm`, [AppImage](https://github.com/AppImage/appimagetool), `.tar.gz`, APK) |
| `sistema.rs` | Obrir fitxers i carpetes, porta-retalls, idioma del sistema, mida del text i programa que obre els EPUB |
| `ajustes.rs` | Configuració a `config.toml` |
| `actualizador.rs`, `actualizaciones.rs` | L'actualitzador: el de dins (sense interfície) i el de la finestra |
| `demo.rs` | Dades d'exemple per a les captures (`--demo`, `--capturas`) |

### Interfície (`ui/`), Android i empaquetatge

| Carpeta | Contingut |
|---|---|
| `ui/` | `app.slint` (finestra i dreceres), `tema.slint`, `componentes.slint`, `bandeja.slint`, `pantallas/` (Inici, Convertint, Resum, Configuració i Quant a) |
| `ui/estilos/` | Els dos estils: `fluent/` (Windows i Linux, amb les icones de [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons)) i `material/` (Android, amb [Material Symbols](https://github.com/google/material-design-icons)). `build.rs` tria el de cada sistema |
| `ui/traducciones/` | Els `.po` de castellà, català i anglès (`@tr()` de [Slint](https://github.com/slint-ui/slint)), mantinguts amb `herramientas/traducciones.py` |
| `ui/icono/` | La icona de l'aplicació («Llibre i fletxa»): SVG, PNG, `.ico` i els recursos d'Android |
| `android/` | La capa de [Java](https://github.com/openjdk/jdk): `MainActivity`, `ServicioConversion` i `ProveedorArchivos`; el manifest; `construir-apk.sh` i `probar-emulador.sh` |
| `packaging/` | `windows/` (script d'[Inno Setup](https://github.com/jrsoftware/issrc), empaquetatge i proves), `linux/` (empaquetatge, compilació a AlmaLinux 9, proves, `AppRun` i els scripts dels paquets) i `instalar/` (la plantilla d'`INSTALAR-<versió>`) |
| `herramientas/` | `recursos.sh`, `validar-epub.sh`, `probar-actualizacion.sh` i el seu servidor de proves, `traducciones.py`, `icono.py`, `iconos.sh` i `pdf-de-prueba.py` |
| `.github/workflows/` | `pruebas.yml` (a cada *push*) i `compilar.yml` (paquets, proves de cadascun i publicació) |

### Característiques de Cargo

| Crate | Característica | Per a què |
|---|---|---|
| `nucleo` | `ocr` (per defecte) | L'OCR, amb `ort`. Sense ella, `convertir` dona `Error::Ocr` si cal |
| `pdf-epub-app` | `actualizador` (per defecte) | Cercar, baixar, comprovar i instal·lar versions ([ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls), [sha2](https://github.com/RustCrypto/hashes), [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) i [serde_json](https://github.com/serde-rs/json)) |
| `pdf-epub-app` | `pruebas-actualizacion` | Només per provar l'actualitzador amb un servidor que imita GitHub. **Mai a les versions publicades** |
| `pdf-epub-app` | `play` | L'esquelet de la variant de Google Play (sense «Accés a tots els fitxers», sense actualitzador i sense permís d'internet). De moment no es publica |

## 🔄 Com es converteix un PDF

1. **Validar.** Es mira la signatura `%PDF-` als primers 1024 bytes (no n'hi ha prou amb l'extensió). Si ja existeix l'`.epub`, segons l'opció es deixa (`YaExistia`), se substitueix o es numera (`Llibre (2).epub`). Amb la simulació es retorna la destinació sense fer res més.
2. **Triar el mode.** `Texto` i `Paginas` són directes. A `Automatico` es compten els caràcters per pàgina en una mostra de fins a 40 pàgines repartides pel document: amb 50 o més, és un llibre de text. Amb menys, es passen per l'OCR tres pàgines (a un quart, a la meitat i a tres quarts del document): si en surten almenys 600 lletres de prosa per pàgina de mitjana i confiança de 0,6 o més, és un **llibre escanejat** (text amb OCR); si no, o si l'OCR no està disponible, és un còmic, un mapa o semblant i es fa amb **pàgines com a imatge**.
3. **Llegir amb [PDFium](https://pdfium.googlesource.com/pdfium/)** (`pdf.rs`):
   - El text s'agrupa en línies i cada línia en trams amb la mateixa mida, negreta i cursiva. L'ordre de lectura és el que dona [PDFium](https://pdfium.googlesource.com/pdfium/).
   - Les imatges no s'extreuen en brut: es renderitza la seva zona de la pàgina, que respecta girs, màscares i transparències. Es reescalen al costat màxim triat i es codifiquen com a JPEG (fotos opaques) o PNG (transparències i dibuixos amb pocs colors).
   - Els traçats vectorials de la pàgina (gràfics, esquemes, taules amb vores) s'agrupen en regions que es renderitzen com a imatge; el text que queda a dins passa a ser el text alternatiu.
   - Els marcadors es llegeixen amb el seu nivell d'aniuament; les metadades donen títol i autor (si semblen bons: es descarten «Microsoft Word…», «Untitled», noms de fitxer… i llavors val el nom del fitxer).
   - Una pàgina és **escanejada** si gairebé no té text (menys de 20 lletres) i una imatge en cobreix almenys el 40 %. Aquestes pàgines, o totes amb `--ocr-todas`, es renderitzen i passen per l'OCR (més avall).
   - La coberta és la imatge gran de la primera pàgina (si en cobreix almenys el 20 %) o, si no, la pàgina sencera renderitzada.
   - Es descarten les imatges que es repeteixen en moltes pàgines (marcs, logotips, adorns). Si una pàgina és quasi tota un dibuix o una imatge i té poc text, va sencera com a imatge; també si el seu text està girat o dispers (rètols d'una figura), perquè com a text no es pot llegir.
4. **Maquetar** (`maqueta.rs`). Són heurístiques sobre la posició i l'estil del text:
   - La mida de lletra més usada és la del cos; les més grans són títols, amb els seus nivells.
   - Es treuen les línies que es repeteixen a dalt o a baix de moltes pàgines (capçaleres i peus) i els números de pàgina.
   - El marge dret de cada pàgina és on acaba el 90 % de les línies de text normal; l'esquerre, on comencen les línies de continuació (les que segueixen una línia plena, que mai obren paràgraf). Així la conversió és determinista: abans sortia d'un `HashMap` amb empats.
   - Un paràgraf nou comença amb sagnat, després d'un buit o quan la línia anterior acaba curta i en punt; també s'uneixen els paràgrafs que continuen a la pàgina següent.
   - S'uneixen les paraules partides amb guionet de final de línia (si el que segueix comença en minúscula) i, en català, la ela geminada (`col-` + `lecció` → `col·lecció`).
   - Es detecten el text centrat i els versos, els separadors d'escena, els títols de part i de capítol (als tres idiomes: «Capítulo», «Capítol», «Chapter»…), els glossaris (deu títols curts o més seguits, en ordre alfabètic, són termes en negreta, no capítols) i els **índexs impresos**, que van al seu propi fitxer amb cada entrada enllaçada al seu capítol.
   - **Notes al peu:** es cerca al final de la pàgina una zona de lletra més petita que comença per una marca (`3`, `*`, `†`…) que també apareix volada al text, i es converteixen en crides i notes.
5. **Idioma.** Si no està fixat, es detecta amb una mostra de text comptant paraules funcionals de cada idioma (`idioma.rs`). Decideix les regles de guionets i els textos que s'afegeixen a l'EPUB.
6. **Capítols i índex.** Surten dels marcadors del PDF, amb tots els seus nivells; si no n'hi ha, dels títols detectats; si tampoc, de trams de pàgines. Cada capítol comença en pàgina nova i els grans es parteixen en fitxers d'uns 100 KB, per un nivell de tall que es tria segons quantes entrades hi ha i quant ocupen.
7. **Escriure l'EPUB** (`epub.rs`): `mimetype` primer i sense comprimir; `META-INF/container.xml`; a `OEBPS/`, els capítols, `nav.xhtml` (índex aniuat, punts de referència i *page-list*), `toc.ncx`, el `content.opf` (amb metadades de títol, autor, idioma, data i accessibilitat de [schema.org](https://schema.org/)), la coberta, les imatges i el CSS d'un dels dos estils. Les notes porten `epub:type="noteref"` i `footnote` si es demanen emergents. Tot l'XML s'escriu a mà, amb el text escapat i sense caràcters de control. L'identificador surt del contingut del PDF: el mateix PDF dona sempre el mateix.
8. **Escriptura segura.** S'escriu `<nom>.epub.part`; si no s'ha cancel·lat, es reanomena. Si alguna cosa falla o es cancel·la, el `.part` s'esborra.

### Maquetació fixa

Amb `Paginas` (o en automàtic si el PDF gairebé no té text i no és un llibre escanejat), `fijo.rs` renderitza cada pàgina com a JPEG amb un costat més llarg una tercera part superior al de les imatges soltes (en un còmic es llegeixen els bocadillos) i la posa al seu fitxer XHTML com un SVG al 100 % de la pantalla, que s'ajusta. L'EPUB és `pre-paginated` i porta els marcadors del PDF com a índex.

## 🔤 OCR

- **Models.** Els [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny oficials de PaddlePaddle en format [ONNX](https://github.com/onnx/onnx) ([detecció](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_det_onnx) i [reconeixement](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_onnx)), uns 6 MB, més el diccionari `dict.txt`. Reconeixen 50 idiomes, però l'aplicació limita els caràcters als de castellà, català i anglès (ASCII, llatí-1, llatí estès A i la puntuació general): sense això, una ratlla solta es llegeix com un ideograma xinès.
- **Motor.** [ONNX Runtime](https://github.com/microsoft/onnxruntime) oficial de Microsoft, carregat en temps d'execució amb `ort` en mode `load-dynamic` des de la carpeta `ocr/` al costat de l'executable (o la de `--ocr`, o la variable `PDF_EPUB_OCR`). **Només es carrega la primera vegada que cal una pàgina escanejada**: sense pàgines escanejades, ni s'obre la biblioteca ni es llegeixen els models. Sense la carpeta `ocr/`, els PDF de text funcionen igual i els escanejats van com a pàgines fixes.
- **Detecció** (DB): la pàgina es renderitza a 1200 px d'amplada (1920 si és apaïsada: dues pàgines escanejades juntes) i es passa a un mapa de probabilitat; les seves taques són les línies, que s'eixamplen com fa [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) i s'uneixen si comparteixen línia.
- **Reconeixement** (CTC): cada línia es retalla a 48 px d'alçada i es llegeix en lots de 12 d'amplada semblant. Cada línia porta la seva confiança i el gruix mitjà del traç, que serveix per distingir els títols en negreta.
- **Després de l'OCR** (`pdf.rs`, `maqueta.rs`): les caixes es converteixen en línies com les del PDF, amb la mida de lletra calibrada i igualada perquè no sembli que canvia a cada línia; s'arreglen els números romans de capítol (`I` i `1` gairebé es confonen) i el que els models no saben llegir: la `¡` d'obertura en castellà (la frase acaba en `!` i no comença per `¡`) i la ela geminada catalana (`l-l` o `l.l` entre lletres → `l·l`). La il·lustració d'una pàgina escanejada es retalla a part.
- **Paral·lelisme.** [PDFium](https://pdfium.googlesource.com/pdfium/) només es fa servir des d'un fil (renderitza les pàgines); altres fils les llegeixen. Hi ha un motor d'OCR per cada quatre nuclis (d'un a quatre), amb els fils restants repartits entre ells, perquè un sol motor no aprofita bé molts nuclis. Cancel·lar buida la cua sense llegir.
- **Confiança.** És la mitjana de les pàgines amb OCR. Per sota de 0,90, l'estat és «Amb OCR, cal revisar».
- **Mesures del desenvolupament** (varien amb l'equip): error per caràcter del 0,08 % en un llibre sencer en castellà (63 pàgines) i del 0,61 % en un de català (40 pàgines), comparant la versió escanejada a 200 ppp amb el PDF amb text; 0,24 s per pàgina amb 32 nuclis, 0,34 amb 8 i 0,55 amb 4. Les pàgines amb fórmules i figures fallen molt: per això les làmines i els dibuixos es queden com a imatge.

## 📑 PDFium

- La biblioteca es cerca, per aquest ordre: la carpeta de `--pdfium`, la variable `PDF_EPUB_PDFIUM`, `lib/` al costat de l'executable, la carpeta de l'executable i, finalment, la del sistema. A Android només es pot enllaçar una vegada per procés: si l'activitat es torna a obrir sense que Android tanqui el procés, es reutilitza la ja carregada.
- Els binaris són les compilacions de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) del codi oficial de [PDFium](https://pdfium.googlesource.com/pdfium/) (versió `chromium/8193`): sense [V8](https://github.com/v8/v8) ni XFA, per a Windows x64, Linux x64 i Android arm64 i x64 (aquest, per a l'emulador). Es baixen amb `herramientas/recursos.sh` amb la seva SHA-256 fixada.
- [PDFium](https://pdfium.googlesource.com/pdfium/) no admet diversos fils alhora: la lectura d'un PDF és seqüencial i només l'OCR, les imatges i la compressió van en paral·lel. A Windows fa servir les fonts del sistema que el PDF no inclogui, així que alguns dibuixos d'imatges (no el text) poden diferir entre Windows i Linux.

## 🔨 Com es construeix cada plataforma

### Recursos externs (`herramientas/recursos.sh`)

`herramientas/recursos.sh [linux-x64|win-x64|android-arm64|android-x64]` baixa de les seves fonts oficials el que l'aplicació porta a dins i comprova la SHA-256 de cada fitxer, fixada al script (si no coincideix, l'esborra i falla). Res d'això no entra al repositori. Deixa a `recursos/<plataforma>/`:

| Què | D'on | Versió fixada |
|---|---|---|
| [PDFium](https://pdfium.googlesource.com/pdfium/) | Les compilacions de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) | `chromium/8193` |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | El paquet oficial de Microsoft publicat a [NuGet](https://github.com/NuGet/NuGet.Client) (per a Android, l'AAR que porta a dins) | 1.32.0 |
| Models de l'OCR ([PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR)) | Els models [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny oficials de PaddlePaddle | `det.onnx` i `rec.onnx` |
| Diccionari de l'OCR | `recursos/ocr/dict.txt`, que sí que és al repositori | — |

Amb `PDF_EPUB_COPIAR=1` també els copia a `target/release/` per desenvolupar. [EPUBCheck](https://github.com/w3c/epubcheck) (5.4.0) el baixa `herramientas/validar-epub.sh`, també amb la seva suma fixada.

### Windows

- Es compila a GitHub Actions amb `cargo build --locked --release -p pdf-epub-app -p pdf-epub` a Windows Server 2025. `build.rs` escriu a mà el fitxer de recursos amb la icona (sense `rc.exe` ni més dependències) i l'aplicació arrenca sense finestra de consola.
- `packaging/windows/empaquetar.ps1` ajunta l'aplicació, l'ordre, `pdfium.dll`, la carpeta `ocr/` i la llicència, escriu el fitxer `instalacion` (`portable` o `instalador`) i genera el `.zip` i l'instal·lador amb [Inno Setup](https://github.com/jrsoftware/issrc) (`instalador.iss`).
- L'instal·lador és per usuari (`PrivilegesRequired=lowest`, a `%LOCALAPPDATA%\Programs\pdf-epub`), en castellà, català i anglès (l'idioma triat és també el de l'aplicació: se li passa a `pdf-epub-app --integrar <idioma>`). L'aplicació crea el *mutex* `pdf-epub-app` mentre viu: [Inno Setup](https://github.com/jrsoftware/issrc) el mira (`AppMutex`) per demanar que es tanqui i, en actualitzar des de l'aplicació, per esperar que acabi. Pregunta abans d'instal·lar una versió anterior a la instal·lada.
- Per provar en local des de WSL es pot compilar amb [cargo-xwin](https://github.com/rust-cross/cargo-xwin) (només el mode `clang-cl`): `AR_x86_64_pc_windows_msvc=llvm-ar-21 cargo xwin build …`, perquè `ring` necessita `llvm-ar`. Les versions publicades es compilen sempre a Windows, a GitHub Actions.

### Linux

- `packaging/linux/compilar-almalinux.sh` compila dins d'AlmaLinux 9 (glibc 2.34, la mínima admesa), amb la versió de [Rust](https://github.com/rust-lang/rust) de `RUST_VERSION` (1.100.1 a la CI), i crida `packaging/linux/empaquetar.sh`. Compilat en un sistema amb una glibc més nova, el paquet només valdria per a aquell i els posteriors.
- `empaquetar.sh` prepara la carpeta amb l'aplicació, `libpdfium.so` i `ocr/` i d'allà en treu:
  - El `.deb` i l'`.rpm` amb [nfpm](https://github.com/goreleaser/nfpm) (versió fixada i comprovada amb la seva SHA-256). Instal·len a `/usr/lib/pdf-epub` amb enllaços a `/usr/bin`, el llançador i les icones, i declaren com a dependències les biblioteques del sistema que necessita la finestra. En desinstal·lar del tot, un *script* treu a cada usuari el menú contextual que va posar l'aplicació.
  - L'[AppImage](https://github.com/AppImage/appimagetool), sense `appimagetool`: una imatge `squashfs` (de [squashfs-tools](https://github.com/plougher/squashfs-tools), comprimida amb [zstd](https://github.com/facebook/zstd)) enganxada a l'arrencada [type2-runtime](https://github.com/AppImage/type2-runtime), fixada per la seva suma. Aquesta arrencada no necessita `libfuse2`. `AppRun` obre l'aplicació o, si el primer argument és `pdf-epub`, l'ordre.
  - El `.tar.gz`, amb el fitxer `instalacion` a `tar.gz`.
- Cada paquet porta el fitxer `instalacion` (`deb`, `rpm` o `tar.gz`) al costat de l'executable; l'[AppImage](https://github.com/AppImage/appimagetool) es reconeix per `$APPIMAGE`.

### Android

- `android/construir-apk.sh [--variante github|play] [arm64-v8a|x86_64]` construeix l'APK **sense [Gradle](https://github.com/gradle/gradle) ni [AndroidX](https://github.com/androidx/androidx)**, amb les eines de l'SDK i de l'[NDK](https://github.com/android/ndk) d'Android:
  1. `cargo ndk` ([cargo-ndk](https://github.com/bbqsrc/cargo-ndk), 4.1.2) compila `libpdfepub.so` amb el perfil `android` (`opt-level = "s"`, perquè ocupi menys) i s'hi afegeixen `libpdfium.so` i `libonnxruntime.so`.
  2. `aapt2` compila els recursos (la icona adaptativa i la de les notificacions) i enllaça el manifest, que porta la versió (`versionCode` = major·10000 + menor·100 + pedaç). Mínim Android 9 (SDK 28), objectiu Android 16 (SDK 36).
  3. `javac` compila les tres classes de [Java](https://github.com/openjdk/jdk) i `d8` les passa a `classes.dex`; un petit script de [Python](https://github.com/python/cpython) els afegeix a l'APK juntament amb les biblioteques, **sense comprimir** (`extractNativeLibs="false"`), per carregar-les directament des de l'APK.
  4. `zipalign -P 16` alinea a 16 KB (ho exigeix Android 15 i posteriors) i [apksigner](https://android.googlesource.com/platform/tools/apksig) signa amb la clau de l'aplicació (`PDF_EPUB_KEYSTORE` i la seva contrasenya, fora del repositori) o, només per provar, amb la de depuració, i ho avisa.
- Els models de l'OCR van als *assets* i l'activitat els copia a la carpeta de l'aplicació la primera vegada. L'APK d'arm64 ronda els 64 MB: [ONNX Runtime](https://github.com/microsoft/onnxruntime) ocupa uns 36 MB sense comprimir.
- La capa de [Java](https://github.com/openjdk/jdk) és molt petita: `MainActivity` (l'activitat de [Slint](https://github.com/slint-ui/slint): selectors de fitxers i carpetes, permís «Accés a tots els fitxers», obrir EPUB i porta-retalls), `ServicioConversion` (servei en primer pla amb la notificació de progrés i «Cancel·la») i `ProveedorArchivos` (dona a una altra aplicació, el lector, una adreça `content://` d'un EPUB, només de lectura). **[Java](https://github.com/openjdk/jdk) mai no crida [Rust](https://github.com/rust-lang/rust):** guarda el que arriba (els PDF d'«Obre amb» o «Comparteix», el que s'ha triat, el «Cancel·la» de la notificació) i un temporitzador de [Rust](https://github.com/rust-lang/rust) ho recull cada 300 ms. [Rust](https://github.com/rust-lang/rust) sí que crida [Java](https://github.com/openjdk/jdk) per JNI.
- La variant `play` treu del manifest les línies marcades `VARIANTE-GITHUB` (el permís de tots els fitxers, internet i la instal·lació de paquets) i es compila sense l'actualitzador. És només l'esquelet: de moment només es publica la variant de GitHub.

### Integració contínua (`.github/workflows/`)

| Flux | Quan | Què fa |
|---|---|---|
| `pruebas.yml` | A cada *push* i *pull request* | `cargo clippy` amb avisos com a errors, `cargo test --workspace`, i converteix els dos PDF de `tests/corpus` amb l'ordre i els valida amb [EPUBCheck](https://github.com/w3c/epubcheck) |
| `compilar.yml` | Amb una etiqueta `v*` o a mà | Compila i empaqueta Windows, Linux i Android; prova cada paquet; i, si hi ha etiqueta, publica |

`compilar.yml`, en detall: compila Windows a `windows-2025`, Linux en un contenidor d'AlmaLinux 9 i Android a Ubuntu amb l'[NDK](https://github.com/android/ndk) de la imatge; prova cada paquet (vegeu *Proves*); i la feina `publicar` comprova que l'etiqueta coincideix amb la versió de `Cargo.toml` i que hi són els set fitxers, genera `INSTALAR-<versió>` (en `.md` i `.txt`, als tres idiomes, substituint `{VERSION}` a la plantilla), calcula `SHA256SUMS.txt`, fa l'atestació de procedència amb [actions/attest-build-provenance](https://github.com/actions/attest-build-provenance) (només si el repositori és públic), signa cada fitxer amb [minisign](https://github.com/jedisct1/minisign) i comprova cada signatura amb la clau pública que porta l'aplicació (la llegeix d'`actualizador.rs`), i crea la Release amb les notes de la secció d'aquella versió de `CHANGELOG.md`. Mentre el repositori és privat, la Release surt **en esborrany**. Els *secrets* que necessita són `MINISIGN_SECRET_KEY`, `MINISIGN_PASSWORD`, `ANDROID_KEYSTORE` i `ANDROID_KEYSTORE_PASSWORD`.

## 🧪 Proves

| Què | Com |
|---|---|
| Proves de [Rust](https://github.com/rust-lang/rust) | `cargo test --workspace` i `cargo clippy --locked --workspace --all-targets -- -D warnings`, a cada *push* (`pruebas.yml`). Cobreixen la maquetació, la detecció d'idioma, la configuració, la instància única, la integració amb el sistema i l'actualitzador. La interfície es prova amb el backend de proves de [Slint](https://github.com/slint-ui/slint), que simula clics |
| Corpus i [EPUBCheck](https://github.com/w3c/epubcheck) | `tests/corpus` té dos PDF públics (*El Quijote*, un amb text i un d'escanejat, per a l'OCR). `pruebas.yml` els converteix i els valida amb [EPUBCheck](https://github.com/w3c/epubcheck) (`herramientas/validar-epub.sh`): sense errors ni avisos. Al desenvolupament, a més, hi ha un corpus privat d'unes quantes desenes de PDF (novel·les, assaigs, articles, còmics, revistes, escanejats) que no es publica: cada canvi de maquetació es comprova amb tots, i els EPUB es revisen a mà en un lector com [Calibre](https://github.com/kovidgoyal/calibre) |
| Autoprova de l'aplicació | Amb `PDF_EPUB_AUTOPRUEBA=<carpeta>`, l'aplicació converteix el que se li passa, fa captures, desa el resum i es tanca sola. És el que fan servir les proves dels paquets |
| Windows | `packaging/windows/probar.ps1`, a Windows Server 2022 (la base de Windows 10) i 2025 (la de Windows 11): instal·la en silenci, comprova el menú contextual i «Obre amb», converteix amb l'ordre i amb l'aplicació, simula l'actualització com l'aplicació, rebutja instal·lar una versió anterior, desinstal·la sense deixar res i prova la portàtil |
| Linux | `packaging/linux/probar.sh`, en contenidors d'Ubuntu 22.04, 24.04 i 26.04, Debian 12 i 13, AlmaLinux 9 i 10, Fedora, openSUSE Tumbleweed i Arch (aquesta, només amb l'[AppImage](https://github.com/AppImage/appimagetool)): instal·la el paquet, comprova que no falta cap biblioteca, converteix, obre la finestra (a X11 i a Wayland, on la distribució ho permet), mira el menú contextual i desinstal·la sense deixar res. En local, `packaging/linux/probar-en-contenedores.sh` fa el mateix amb [podman](https://github.com/containers/podman) |
| Android | `android/probar-emulador.sh`, en un emulador d'Android 15: instal·la l'APK, dona el permís, obre amb «Obre amb» un PDF amb text i un d'escanejat i espera els seus EPUB |
| Actualitzador | `herramientas/probar-actualizacion.sh linux\|android\|deb\|rpm\|windows [--manipular]`: vegeu *L'actualitzador per dins* |
| Cancel·lar | L'exemple `cancelar` cancel·la una conversió als N segons i mesura quant triga a aturar-se (menys d'1 s amb OCR) |

El resultat d'una versió mai no es dona per bo fins que passen totes les proves dels paquets: `publicar` en depèn.

Eines de desenvolupament a `crates/nucleo/examples/`: `volcar` (les línies d'unes pàgines amb la seva mida, estil i posició), `cajas` (caixes de pàgina i matrius de les imatges), `ocr_lineas` i `ocr_cer` (el que llegeix l'OCR i la seva taxa d'error per caràcter), `crear_escaneado` (fa un PDF «escanejat» a partir d'un altre), `montaje` (fulls de contactes d'imatges) i `cancelar`.

## 🔁 L'actualitzador per dins

És a `crates/app/src/actualizador.rs` (sense interfície) i `actualizaciones.rs` (finestra i instal·lació de cada sistema). Va a la característica `actualizador`.

1. **Com està instal·lada l'aplicació** (`paquete.rs`): el fitxer `instalacion` al costat de l'executable diu `instalador`, `portable`, `deb`, `rpm` o `tar.gz`; l'[AppImage](https://github.com/AppImage/appimagetool) es reconeix per `$APPIMAGE`; Android, per ser-ho. Sense aquest fitxer (compilada a mà) només avisa. D'això surten el nom del fitxer a baixar i si el menú contextual ve activat.
2. **Cercar.** En obrir, si «Busca actualitzacions en obrir» està activat i han passat 24 hores des de l'última cerca amb resposta, cerca als 3 segons, sense endarrerir la finestra (`actualizaciones.txt`, a la carpeta de configuració, desa quan es va cercar i quina versió es va obrir l'última vegada). «Busca ara» cerca sempre i diu el que troba. La cerca és un `GET` a `https://api.github.com/repos/danimagan/pdf-epub/releases/latest` amb l'agent `pdf-epub/<versió>`. Un `404` (no hi ha cap Release publicada) compta com a «al dia»; sense connexió, no es diu res.
3. **Llegir la resposta.** S'ignoren els fitxers l'adreça dels quals no comenci per `https://github.com/danimagan/pdf-epub/releases/download/`, o amb rutes al nom. La versió ha de ser `X.Y.Z` amb només xifres ASCII. Es cerquen pel seu nom exacte el fitxer d'aquest sistema, el seu `.minisig` i `SHA256SUMS.txt`; si en falta algun, no es pot actualitzar sol i «Baixa» obre la pàgina de la Release.

   | Instal·lació | Fitxer |
   |---|---|
   | Windows, instal·lador | `pdf-epub-<v>-windows-x64-instalador.exe` |
   | Linux, `.deb` | `pdf-epub_<v>_amd64.deb` |
   | Linux, `.rpm` | `pdf-epub-<v>-1.x86_64.rpm` |
   | Linux, [AppImage](https://github.com/AppImage/appimagetool) | `pdf-epub-<v>-x86_64.AppImage` |
   | Android | `pdf-epub-<v>-android-arm64.apk` |

   El `.zip` portàtil i el `.tar.gz` no s'actualitzen sols.
4. **Baixar i comprovar.** Primer es llegeixen `SHA256SUMS.txt` (com a molt 64 KB) i la signatura (4 KB); la signatura ha de descodificar-se i el seu comentari signat ha de portar `file:<nom>` d'aquest fitxer. Després es baixa el fitxer (com a molt 1 GB) a `<fitxer>.part` calculant alhora la seva SHA-256 i el BLAKE2b que signa [minisign](https://github.com/jedisct1/minisign), amb avanç i Cancel·la. Només si **coincideixen la suma, la signatura (amb la clau pública `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`) i el nom**, es reanomena; si no, s'esborra tot. La baixada va a la memòria cau de l'usuari (`%LOCALAPPDATA%\pdf-epub\actualizacion` a Windows, `~/.cache/pdf-epub/actualizacion` a Linux, la carpeta de l'aplicació a Android) i només guarda l'última.
5. **Instal·lar**, si no hi ha una conversió en marxa (si n'hi ha, espera que acabi):
   - **Windows:** llança l'instal·lador amb `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /REABRIR=1 /LANG=<es|ca|en>` i es tanca. L'instal·lador espera que l'aplicació acabi (pel *mutex*), instal·la a sobre i, amb `/REABRIR=1`, la torna a obrir.
   - **Linux, `.deb` i `.rpm`:** el gestor de paquets amb [polkit](https://github.com/polkit-org/polkit) (`pkexec`, per la seva ruta completa, perquè no fa servir el `PATH` de l'usuari): `apt-get install`, `dnf install -y` o `zypper --non-interactive install --allow-unsigned-rpm` i, si no n'hi ha cap, `rpm -U --nosignature`. Els paquets no porten signatura de `rpm`: la seva autenticitat ja s'ha comprovat amb la suma i la signatura [minisign](https://github.com/jedisct1/minisign). Com a `root` no es fa servir `pkexec`. Si es tanca la finestra de la contrasenya (`pkexec` dona 126), es pren com a cancel·lat.
   - **Linux, [AppImage](https://github.com/AppImage/appimagetool):** copia el fitxer nou al costat del vell, com a `.pdf-epub-actualizacion.part` amb permisos `755`, i el reanomena a sobre. Després s'obre el nou, sense les variables de l'[AppImage](https://github.com/AppImage/appimagetool) vell (`APPIMAGE`, `APPDIR`, `ARGV0`, `OWD`).
   - **Android:** obre l'instal·lador del sistema. La primera vegada obre «Instal·la aplicacions desconegudes» i continua sola en tornar. Si es tanca l'instal·lador sense instal·lar, «Actualitza» l'obre una altra vegada sense baixar de nou.
6. **Després.** Quan s'obre la versió nova, diu «Actualitzada a la versió X» (en verd, amb «Novetats»).

**Proves de l'actualitzador.** Vuit proves automàtiques (versions, respostes rares o manipulades de GitHub, noms amb rutes, sumes, signatures i cada quant cercar) i una més, marcada com a ignorada (`--ignored`), contra el GitHub de veritat (l'última Release del repositori de [Slint](https://github.com/slint-ui/slint), només per comprovar l'HTTPS i la lectura). De punta a punta, `herramientas/probar-actualizacion.sh` fa servir un servidor que imita GitHub (`herramientas/servidor-actualizaciones.py`, només a `127.0.0.1`) i una clau [minisign](https://github.com/jedisct1/minisign) d'usar i llençar: compila l'aplicació amb la característica `pruebas-actualizacion` (que canvia, en compilar, d'on es baixa i amb quina clau es comprova: `PDF_EPUB_PRUEBAS_URL` i `PDF_EPUB_PRUEBAS_CLAVE`) i la versió 0.9.0 cerca, baixa, comprova i instal·la la 0.9.1 i obre la nova; amb `--manipular`, el servidor canvia un byte del fitxer i l'aplicació l'ha de rebutjar i deixar la versió vella. Es prova amb l'[AppImage](https://github.com/AppImage/appimagetool), el `.deb` (Ubuntu), l'`.rpm` (Fedora), l'instal·lador de Windows i l'APK a l'emulador.

## 🧠 Decisions importants i el seu perquè

| Decisió | Per què |
|---|---|
| **[Rust](https://github.com/rust-lang/rust)** per al nucli i la interfície | Executable natiu sense intèrpret ni màquina virtual, arrencada en mil·lisegons, paral·lelisme segur i el mateix nucli per a Windows, Linux i Android. L'ordre de terminal pesa uns 2,4 MB |
| **[PDFium](https://pdfium.googlesource.com/pdfium/)** per llegir els PDF | És el lector de Chromium; dona el text amb posició, mida i estil, les imatges, els marcadors i les metadades, i renderitza pàgines. Llicència BSD, amb binaris per a les tres plataformes. Altres biblioteques de PDF amb llicència AGPL obligarien que l'aplicació també ho fos |
| **EPUB escrit a mà** (ZIP i XML propis, sense una biblioteca d'EPUB) | Control total de la coberta, l'índex, la *page-list*, les notes i el CSS, i gairebé no pesa |
| **OCR propi sobre `ort`** i no una biblioteca d'OCR ja feta | Una biblioteca d'OCR afegia unes 248 dependències i 11 MB; l'OCR propi puja l'executable d'1,9 a 2,35 MB i dona la mateixa precisió. `ort` va en `load-dynamic` i sense baixades: fa servir l'[ONNX Runtime](https://github.com/microsoft/onnxruntime) oficial de Microsoft, no el d'un altre distribuïdor |
| **[PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny** | A la comparativa (13 pàgines de prosa) va donar un 0,32 % d'error per caràcter, el doble de ràpid (0,54 s per pàgina) i la meitat de pes (6 MB) que PP-OCRv5 *mobile* amb el reconeixedor llatí, amb una precisió equivalent a la pràctica |
| **[ONNX Runtime](https://github.com/microsoft/onnxruntime) complet** i no [tract](https://github.com/sonos/tract) ([Rust](https://github.com/rust-lang/rust) pur) | [tract](https://github.com/sonos/tract) no sap analitzar l'operació `Resize` dels detectors. Pesa més (35 MB a Linux, 21 a Windows i uns 18 per arquitectura a Android), però és més senzill i robust |
| **OCR sempre dins del paquet** | Perquè tot funcioni sense connexió des del primer moment, encara que l'instal·lador i l'APK creixin. Només es carrega si cal |
| **Idioma detectat per paraules funcionals** i no amb un model estadístic | Encerta a tots els PDF de prova i l'executable passa de 16 MB a 1,9 MB |
| **Mode automàtic per document i per pàgina** | Els llibres de text flueixen; els còmics i els mapes van com a imatge; els escanejats amb prosa passen per l'OCR; i dins d'un llibre, les làmines i els dibuixos es queden com a imatge (un cariotip que l'OCR llegia com «1111») |
| **`.epub.part` i reanomenament** | Cancel·lar o fallar mai no deixa un EPUB a mitges, i el PDF no es toca |
| **Sense preguntes durant una conversió** | Tot surt de la configuració desada: així val igual des de la finestra, el menú contextual i «Obre amb» |
| **Configuració en un `config.toml` escrit a mà** | Només hi ha claus amb números i booleans: no cal una biblioteca de TOML, i un valor estrany s'ignora |
| **Una sola finestra** amb un port local i clau aleatòria, i un fitxer de bloqueig | Amb el menú contextual, Windows obre un procés per fitxer i tots alhora; la principal és la que bloqueja `instancia.bloqueo` i les altres li passen els seus fitxers així que escolta. Sense la clau, el missatge s'ignora |
| **Estil de cada sistema:** Fluent a Windows i Linux, Material a Android | Que l'aplicació sembli de la casa. A Linux es fa servir Fluent i no [Qt](https://code.qt.io/cgit/qt/qtbase.git/): l'estil `qt` de [Slint](https://github.com/slint-ui/slint) necessita les biblioteques de [Qt](https://code.qt.io/cgit/qt/qtbase.git/) en executar, i l'aplicació ha de funcionar igual en un [AppImage](https://github.com/AppImage/appimagetool), un `.deb` o la portàtil, en qualsevol escriptori |
| **[Slint](https://github.com/slint-ui/slint)**, la mateixa interfície a les tres plataformes | Natiu en [Rust](https://github.com/rust-lang/rust), lleuger (sense navegador), accessible i amb Android en [Rust](https://github.com/rust-lang/rust). La llicència *royalty-free* de [Slint](https://github.com/slint-ui/slint) només demana indicar-ne l'ús, i «Quant a» porta `AboutSlint`; l'aplicació continua sent MIT |
| **Android amb [Java](https://github.com/openjdk/jdk) mínim i sense [Gradle](https://github.com/gradle/gradle)** | Només cal [Java](https://github.com/openjdk/jdk) per al que només existeix a l'API d'Android (intents, permisos, notificacions, servei). Construir amb les eines de l'SDK manté l'APK petit i el procés reproduïble |
| **«Accés a tots els fitxers» a Android** (amb carpeta de reserva) | En obrir un PDF des d'una altra aplicació, Android dona permís per llegir-lo, no per escriure a la seva carpeta. Amb aquest permís l'EPUB va al costat del PDF; sense ell, a `Download/pdf-epub/` |
| **[minisign](https://github.com/jedisct1/minisign) a més de SHA-256**, i el nom del fitxer dins del comentari signat | La suma va a la mateixa Release i no demostra res si algú la manipula; la signatura, amb la clau fora de GitHub, sí. El nom signat evita que valgui un fitxer autèntic d'una altra versió |
| **[ureq](https://github.com/algesten/ureq) amb [rustls](https://github.com/rustls/rustls) i [ring](https://github.com/briansmith/ring)** i les arrels de [webpki-roots](https://github.com/rustls/webpki-roots) | Client HTTPS petit, sense [OpenSSL](https://github.com/openssl/openssl) ni [CMake](https://github.com/Kitware/CMake) ([aws-lc-rs](https://github.com/aws/aws-lc-rs) necessitaria [CMake](https://github.com/Kitware/CMake) i C++ per a Android i Windows). El que s'instal·la no es refia de TLS, sinó de la signatura |
| **Compilar a AlmaLinux 9** | Amb glibc 2.34, el paquet val a qualsevol distribució des d'Ubuntu 22.04 i Debian 12 |
| **[AppImage](https://github.com/AppImage/appimagetool) amb `type2-runtime`** | No necessita `libfuse2`, que moltes distribucions ja no porten |
| **Instal·lador de Windows per usuari** | Sense permisos d'administrador i amb el registre d'`HKCU` per al menú contextual |
| **Els textos que s'afegeixen a l'EPUB, en l'idioma del llibre** | El lector (amb el seu diccionari i els seus guionets) i el llibre han de coincidir, encara que la interfície estigui en un altre idioma |
| **Errors del nucli traduïts** | Cada error té el seu text als tres idiomes: no surt castellà amb la interfície en català o en anglès |

## 📄 Llicències

L'aplicació és [MIT](../LICENSE). Les biblioteques de tercers i les seves llicències són al [README](../README_ca.md#-crèdits-i-biblioteques-de-tercers); les claus i la publicació, a [SECURITY_ca.md](../SECURITY_ca.md).
