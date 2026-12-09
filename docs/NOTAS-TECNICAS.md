**Castellano** · [Català](NOTAS-TECNICAS_ca.md) · [English](NOTAS-TECNICAS_en.md)

# 🧩 Notas técnicas

Cómo está hecho **Conversor PDF a EPUB** (**pdf->epub**) por dentro: la arquitectura, qué pasa desde que se abre un PDF hasta que se escribe el EPUB, el OCR, cómo se construye y se prueba cada plataforma, el actualizador y por qué se tomaron las decisiones importantes. Para usarlo basta el [README](../README.md); esto es para quien quiera entender el código o tocarlo. Si algo de aquí no coincide con el código, manda el código.

> [!NOTE]
> Los nombres de módulos, funciones y opciones del código están en castellano, igual que los comentarios.

## 🧭 Arquitectura

Es un *workspace* de [Cargo](https://github.com/rust-lang/cargo) en [Rust](https://github.com/rust-lang/rust) (edición 2024) con tres crates:

| Crate | Qué es | Dependencias propias |
|---|---|---|
| `crates/nucleo` | La conversión: PDF → modelo de libro → EPUB. **Sin interfaz ni red.** Solo avisa de lo que hace con eventos | [pdfium-render](https://github.com/ajrcarey/pdfium-render), [image](https://github.com/image-rs/image), [zip](https://github.com/zip-rs/zip2) y, con la característica `ocr` (por defecto), [ort](https://github.com/pykeio/ort) |
| `crates/cli` | La orden `pdf-epub`: pruebas, scripts y depuración | Solo `nucleo` |
| `crates/app` | La app con interfaz de [Slint](https://github.com/slint-ui/slint), la misma en Windows, Linux y Android (en Android es la biblioteca `libpdfepub.so`) | `nucleo`; el actualizador y lo propio de cada sistema, más abajo |

Como el núcleo no sabe nada de la interfaz, la orden, la ventana, el modo en segundo plano y Android usan exactamente el mismo código de conversión. Su contrato son tres cosas: `Opciones` (lo que se pide), `Evento` (`Empieza`, `Pagina`, `Ocr`, `Escribiendo` y `Termina`, para el progreso) y `Estado` (`Convertido` con sus `Detalles`, `YaExistia`, `Simulado` o `Fallo`). Cancelar es un `AtomicBool` que el núcleo mira entre páginas.

### Núcleo (`crates/nucleo/src`)

| Módulo | Qué hace |
|---|---|
| `lib.rs` | `convertir` (un PDF) y `convertir_lote` (archivos y carpetas): valida, elige el modo, llama al resto y escribe de forma segura. También `expandir` (recorre carpetas) y la detección de PDF por su firma |
| `pdf.rs` | Lectura con [PDFium](https://pdfium.googlesource.com/pdfium/): líneas de texto con su estilo y posición, imágenes, regiones vectoriales, marcadores y metadatos; renderizado de páginas; y el reparto de las páginas escaneadas al OCR |
| `maqueta.rs` | Maquetación: de las líneas sueltas a párrafos, títulos, notas, capítulos e índice |
| `ocr.rs` | OCR con los modelos [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny sobre [ONNX Runtime](https://github.com/microsoft/onnxruntime) |
| `libro.rs` | Modelo intermedio: capítulos, bloques, imágenes, notas, portada y metadatos |
| `epub.rs` | Escritura del EPUB 3 de texto adaptable |
| `fijo.rs` | Escritura del EPUB de maquetación fija (cada página, una imagen) |
| `idioma.rs` | Detección del idioma del libro y textos que se añaden al EPUB en cada idioma |

### App (`crates/app/src`)

| Módulo | Qué hace |
|---|---|
| `escritorio.rs`, `main.rs` | Arranque en Windows y Linux: argumentos (`--menu`, `--subcarpetas`, `--sin-subcarpetas`, `--integrar`, `--quitar-integracion`…), ventana y autoprueba |
| `android.rs` | Arranque en Android: la actividad de [Slint](https://github.com/slint-ui/slint) y las llamadas a [Java](https://github.com/openjdk/jdk) por JNI ([jni](https://github.com/jni-rs/jni-rs)) |
| `comun.rs`, `trabajo.rs` | Lo que hace igual la ventana en los tres sistemas: cola, Cancelar, configuración y resumen. `trabajo.rs` tiene el hilo que convierte la cola con el núcleo y manda avisos a la ventana |
| `instancia.rs` | Una sola ventana: la segunda instancia le pasa sus archivos a la primera |
| `bandeja.rs` | Modo en segundo plano: icono junto al reloj y aviso al terminar |
| `integracion.rs` | Menú contextual, «Abrir con» y lanzador de cada sistema |
| `paquete.rs` | Cómo está instalada la app (instalador, portable, `.deb`, `.rpm`, [AppImage](https://github.com/AppImage/appimagetool), `.tar.gz`, APK) |
| `sistema.rs` | Abrir archivos y carpetas, portapapeles, idioma del sistema, tamaño del texto y programa que abre los EPUB |
| `ajustes.rs` | Configuración en `config.toml` |
| `actualizador.rs`, `actualizaciones.rs` | El actualizador: lo de dentro (sin interfaz) y lo de la ventana |
| `demo.rs` | Datos de ejemplo para las capturas (`--demo`, `--capturas`) |

### Interfaz (`ui/`), Android y empaquetado

| Carpeta | Contenido |
|---|---|
| `ui/` | `app.slint` (ventana y atajos), `tema.slint`, `componentes.slint`, `bandeja.slint`, `pantallas/` (Inicio, Convirtiendo, Resumen, Configuración y Acerca de) |
| `ui/estilos/` | Los dos estilos: `fluent/` (Windows y Linux, con los iconos de [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons)) y `material/` (Android, con [Material Symbols](https://github.com/google/material-design-icons)). `build.rs` elige el de cada sistema |
| `ui/traducciones/` | Los `.po` de castellano, catalán e inglés (`@tr()` de [Slint](https://github.com/slint-ui/slint)), mantenidos con `herramientas/traducciones.py` |
| `ui/icono/` | El icono de la app («Libro y flecha»): SVG, PNG, `.ico` y los recursos de Android |
| `android/` | La capa de [Java](https://github.com/openjdk/jdk): `MainActivity`, `ServicioConversion` y `ProveedorArchivos`; el manifiesto; `construir-apk.sh` y `probar-emulador.sh` |
| `packaging/` | `windows/` (script de [Inno Setup](https://github.com/jrsoftware/issrc), empaquetado y pruebas), `linux/` (empaquetado, compilación en AlmaLinux 9, pruebas, `AppRun` y los scripts de los paquetes) e `instalar/` (la plantilla de `INSTALAR-<versión>`) |
| `herramientas/` | `recursos.sh`, `validar-epub.sh`, `probar-actualizacion.sh` y su servidor de pruebas, `traducciones.py`, `icono.py`, `iconos.sh` y `pdf-de-prueba.py` |
| `.github/workflows/` | `pruebas.yml` (en cada *push*) y `compilar.yml` (paquetes, pruebas de cada uno y publicación) |

### Características de Cargo

| Crate | Característica | Para qué |
|---|---|---|
| `nucleo` | `ocr` (por defecto) | El OCR, con `ort`. Sin ella, `convertir` da `Error::Ocr` si se necesita |
| `pdf-epub-app` | `actualizador` (por defecto) | Buscar, descargar, comprobar e instalar versiones ([ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls), [sha2](https://github.com/RustCrypto/hashes), [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) y [serde_json](https://github.com/serde-rs/json)) |
| `pdf-epub-app` | `pruebas-actualizacion` | Solo para probar el actualizador con un servidor que imita a GitHub. **Nunca en las versiones publicadas** |
| `pdf-epub-app` | `play` | El esqueleto de la variante de Google Play (sin «Acceso a todos los archivos», sin actualizador y sin permiso de internet). De momento no se publica |

## 🔄 Cómo se convierte un PDF

1. **Validar.** Se mira la firma `%PDF-` en los primeros 1024 bytes (no basta la extensión). Si ya existe el `.epub`, según la opción se deja (`YaExistia`), se sustituye o se numera (`Libro (2).epub`). Con la simulación se devuelve el destino sin hacer nada más.
2. **Elegir el modo.** `Texto` y `Paginas` son directos. En `Automatico` se cuentan los caracteres por página en una muestra de hasta 40 páginas repartidas por el documento: con 50 o más, es un libro de texto. Con menos, se pasan por el OCR tres páginas (a un cuarto, la mitad y tres cuartos del documento): si salen al menos 600 letras de prosa por página de media y confianza de 0,6 o más, es un **libro escaneado** (texto con OCR); si no, o si el OCR no está disponible, es un cómic, un mapa o similar y se hace con **páginas como imagen**.
3. **Leer con [PDFium](https://pdfium.googlesource.com/pdfium/)** (`pdf.rs`):
   - El texto se agrupa en líneas y cada línea en tramos con el mismo tamaño, negrita y cursiva. El orden de lectura es el que da [PDFium](https://pdfium.googlesource.com/pdfium/).
   - Las imágenes no se extraen en bruto: se renderiza su zona de la página, que respeta volteos, giros, máscaras y transparencias. Se reescalan al lado máximo elegido y se codifican como JPEG (fotos opacas) o PNG (transparencias y dibujos con pocos colores).
   - Los trazados vectoriales de la página (gráficos, esquemas, tablas con bordes) se agrupan en regiones que se renderizan como imagen; el texto que queda dentro pasa a ser el texto alternativo.
   - Los marcadores se leen con su nivel de anidamiento; los metadatos dan título y autor (si parecen buenos: se descartan «Microsoft Word…», «Untitled», nombres de archivo… y entonces vale el nombre del archivo).
   - Una página es **escaneada** si casi no tiene texto (menos de 20 letras) y una imagen cubre al menos el 40 %. Esas páginas, o todas con `--ocr-todas`, se renderizan y pasan por el OCR (más abajo).
   - La portada es la imagen grande de la primera página (si cubre al menos el 20 % de ella) o, si no, la página entera renderizada.
   - Se descartan las imágenes que se repiten en muchas páginas (marcos, logotipos, adornos). Si una página es casi toda un dibujo o una imagen y tiene poco texto, va entera como imagen; también si su texto está girado o disperso (rótulos de una figura), porque como texto no se puede leer.
4. **Maquetar** (`maqueta.rs`). Son heurísticas sobre la posición y el estilo del texto:
   - El tamaño de letra más usado es el del cuerpo; los mayores son títulos, con sus niveles.
   - Se quitan las líneas que se repiten arriba o abajo de muchas páginas (cabeceras y pies) y los números de página.
   - El margen derecho de cada página es donde acaba el 90 % de las líneas de texto normal; el izquierdo, donde empiezan las líneas de continuación (las que siguen a una línea llena, que nunca abren párrafo). Así la conversión es determinista: antes salía de un `HashMap` con empates.
   - Un párrafo nuevo empieza con sangría, tras un hueco o cuando la línea anterior acaba corta y en punto; también se unen los párrafos que continúan en la página siguiente.
   - Se unen las palabras partidas con guion de fin de línea (si lo que sigue empieza en minúscula) y, en catalán, la ela geminada (`col-` + `lecció` → `col·lecció`).
   - Se detectan el texto centrado y los versos, los separadores de escena, los títulos de parte y de capítulo (en los tres idiomas: «Capítulo», «Capítol», «Chapter»…), los glosarios (diez títulos cortos o más seguidos, en orden alfabético, son términos en negrita, no capítulos) y los **índices impresos**, que van en su propio archivo con cada entrada enlazada a su capítulo.
   - **Notas al pie:** se busca al final de la página una zona de letra más pequeña que empieza por una marca (`3`, `*`, `†`…) que también aparece volada en el texto, y se convierten en llamadas y notas.
5. **Idioma.** Si no está fijado, se detecta con una muestra de texto contando palabras funcionales de cada idioma (`idioma.rs`). Decide las reglas de guiones y los textos que se añaden al EPUB.
6. **Capítulos e índice.** Salen de los marcadores del PDF, con todos sus niveles; si no hay, de los títulos detectados; si tampoco, de tramos de páginas. Cada capítulo empieza en página nueva y los grandes se parten en archivos de unos 100 KB, por un nivel de corte que se elige según cuántas entradas hay y cuánto ocupan.
7. **Escribir el EPUB** (`epub.rs`): `mimetype` primero y sin comprimir; `META-INF/container.xml`; en `OEBPS/`, los capítulos, `nav.xhtml` (índice anidado, puntos de referencia y *page-list*), `toc.ncx`, el `content.opf` (con metadatos de título, autor, idioma, fecha y accesibilidad de [schema.org](https://schema.org/)), la portada, las imágenes y el CSS de uno de los dos estilos. Las notas llevan `epub:type="noteref"` y `footnote` si se piden emergentes. Todo el XML se escribe a mano, con el texto escapado y sin caracteres de control. El identificador sale del contenido del PDF: el mismo PDF da siempre el mismo.
8. **Escritura segura.** Se escribe `<nombre>.epub.part`; si no se ha cancelado, se renombra. Si algo falla o se cancela, el `.part` se borra.

### Maquetación fija

Con `Paginas` (o en automático si el PDF casi no tiene texto y no es un libro escaneado), `fijo.rs` renderiza cada página como JPEG con un lado mayor un tercio superior al de las imágenes sueltas (en un cómic se leen los bocadillos) y la pone en su archivo XHTML como un SVG al 100 % de la pantalla, que se ajusta. El EPUB es `pre-paginated` y lleva los marcadores del PDF como índice.

## 🔤 OCR

- **Modelos.** Los [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny oficiales de PaddlePaddle en formato [ONNX](https://github.com/onnx/onnx) ([detección](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_det_onnx) y [reconocimiento](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_onnx)), unos 6 MB, más el diccionario `dict.txt`. Reconocen 50 idiomas, pero la app limita los caracteres a los de castellano, catalán e inglés (ASCII, latín-1, latín extendido A y la puntuación general): sin eso, una raya suelta se lee como un ideograma chino.
- **Motor.** [ONNX Runtime](https://github.com/microsoft/onnxruntime) oficial de Microsoft, cargado en tiempo de ejecución con `ort` en modo `load-dynamic` desde la carpeta `ocr/` junto al ejecutable (o la de `--ocr`, o la variable `PDF_EPUB_OCR`). **Solo se carga la primera vez que hace falta una página escaneada**: sin páginas escaneadas, ni se abre la biblioteca ni se leen los modelos. Sin la carpeta `ocr/`, los PDF de texto funcionan igual y los escaneados van como páginas fijas.
- **Detección** (DB): la página se renderiza a 1200 px de ancho (1920 si es apaisada: dos páginas escaneadas juntas) y se pasa a un mapa de probabilidad; sus manchas son las líneas, que se ensanchan como hace [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) y se unen si comparten línea.
- **Reconocimiento** (CTC): cada línea se recorta a 48 px de alto y se lee en lotes de 12 de anchura parecida. Cada línea lleva su confianza y el grosor medio del trazo, que sirve para distinguir los títulos en negrita.
- **Después del OCR** (`pdf.rs`, `maqueta.rs`): las cajas se convierten en líneas como las del PDF, con el tamaño de letra calibrado y igualado para que no parezca que cambia a cada línea; se arreglan los números romanos de capítulo (`I` y `1` casi se confunden) y lo que los modelos no saben leer: la `¡` de apertura en castellano (la frase acaba en `!` y no empieza por `¡`) y la ela geminada catalana (`l-l` o `l.l` entre letras → `l·l`). La ilustración de una página escaneada se recorta aparte.
- **Paralelismo.** [PDFium](https://pdfium.googlesource.com/pdfium/) solo se usa desde un hilo (renderiza las páginas); otros hilos las leen. Hay un motor de OCR por cada cuatro núcleos (de uno a cuatro), con los hilos restantes repartidos entre ellos, porque un motor solo no aprovecha bien muchos núcleos. Cancelar vacía la cola sin leer.
- **Confianza.** Es la media de las páginas con OCR. Por debajo de 0,90, el estado es «Con OCR, revisar».
- **Medidas del desarrollo** (varían con el equipo): error por carácter del 0,08 % en un libro entero en castellano (63 páginas) y del 0,61 % en uno en catalán (40 páginas), comparando la versión escaneada a 200 ppp con el PDF con texto; 0,24 s por página con 32 núcleos, 0,34 con 8 y 0,55 con 4. Las páginas con fórmulas y figuras fallan mucho: por eso las láminas y los dibujos se quedan como imagen.

## 📑 PDFium

- La biblioteca se busca, en este orden: la carpeta de `--pdfium`, la variable `PDF_EPUB_PDFIUM`, `lib/` junto al ejecutable, la carpeta del ejecutable y, por último, la del sistema. En Android solo se puede enlazar una vez por proceso: si la actividad se vuelve a abrir sin que Android cierre el proceso, se reutiliza la ya cargada.
- Los binarios son las compilaciones de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) del código oficial de [PDFium](https://pdfium.googlesource.com/pdfium/) (versión `chromium/8193`): sin [V8](https://github.com/v8/v8) ni XFA, para Windows x64, Linux x64 y Android arm64 y x64 (este, para el emulador). Se descargan con `herramientas/recursos.sh` con su SHA-256 fijada.
- [PDFium](https://pdfium.googlesource.com/pdfium/) no admite varios hilos a la vez: la lectura de un PDF es secuencial y solo el OCR, las imágenes y la compresión van en paralelo. En Windows usa las fuentes del sistema que el PDF no incluya, así que algunos dibujos de imágenes (no el texto) pueden diferir entre Windows y Linux.

## 🔨 Cómo se construye cada plataforma

### Recursos externos (`herramientas/recursos.sh`)

`herramientas/recursos.sh [linux-x64|win-x64|android-arm64|android-x64]` descarga de sus fuentes oficiales lo que la app lleva dentro y comprueba la SHA-256 de cada archivo, fijada en el script (si no coincide, lo borra y falla). Nada de esto entra en el repositorio. Deja en `recursos/<plataforma>/`:

| Qué | De dónde | Versión fijada |
|---|---|---|
| [PDFium](https://pdfium.googlesource.com/pdfium/) | Las compilaciones de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) | `chromium/8193` |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | El paquete oficial de Microsoft publicado en [NuGet](https://github.com/NuGet/NuGet.Client) (para Android, el AAR que lleva dentro) | 1.32.0 |
| Modelos del OCR ([PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR)) | Los modelos [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny oficiales de PaddlePaddle | `det.onnx` y `rec.onnx` |
| Diccionario del OCR | `recursos/ocr/dict.txt`, que sí está en el repositorio | — |

Con `PDF_EPUB_COPIAR=1` también los copia a `target/release/` para desarrollar. [EPUBCheck](https://github.com/w3c/epubcheck) (5.4.0) lo descarga `herramientas/validar-epub.sh`, también con su suma fijada.

### Windows

- Se compila en GitHub Actions con `cargo build --locked --release -p pdf-epub-app -p pdf-epub` en Windows Server 2025. `build.rs` escribe a mano el archivo de recursos con el icono (sin `rc.exe` ni más dependencias) y la app arranca sin ventana de consola.
- `packaging/windows/empaquetar.ps1` junta la app, la orden, `pdfium.dll`, la carpeta `ocr/` y la licencia, escribe el archivo `instalacion` (`portable` o `instalador`) y genera el `.zip` y el instalador con [Inno Setup](https://github.com/jrsoftware/issrc) (`instalador.iss`).
- El instalador es por usuario (`PrivilegesRequired=lowest`, en `%LOCALAPPDATA%\Programs\pdf-epub`), en castellano, catalán e inglés (el idioma elegido es también el de la app: se le pasa a `pdf-epub-app --integrar <idioma>`). La app crea el *mutex* `pdf-epub-app` mientras vive: [Inno Setup](https://github.com/jrsoftware/issrc) lo mira (`AppMutex`) para pedir que se cierre y, al actualizar desde la app, para esperar a que termine. Pregunta antes de instalar una versión anterior a la instalada.
- Para probar en local desde WSL se puede compilar con [cargo-xwin](https://github.com/rust-cross/cargo-xwin) (solo el modo `clang-cl`): `AR_x86_64_pc_windows_msvc=llvm-ar-21 cargo xwin build …`, porque `ring` necesita `llvm-ar`. Las versiones publicadas se compilan siempre en Windows, en GitHub Actions.

### Linux

- `packaging/linux/compilar-almalinux.sh` compila dentro de AlmaLinux 9 (glibc 2.34, la mínima admitida), con la versión de [Rust](https://github.com/rust-lang/rust) de `RUST_VERSION` (1.100.1 en la CI), y llama a `packaging/linux/empaquetar.sh`. Compilado en un sistema con una glibc más nueva, el paquete solo valdría para ese y los posteriores.
- `empaquetar.sh` prepara la carpeta con la app, `libpdfium.so` y `ocr/` y de ahí saca:
  - El `.deb` y el `.rpm` con [nfpm](https://github.com/goreleaser/nfpm) (versión fijada y comprobada con su SHA-256). Instalan en `/usr/lib/pdf-epub` con enlaces en `/usr/bin`, el lanzador y los iconos, y declaran como dependencias las bibliotecas del sistema que necesita la ventana. Al desinstalar del todo, un *script* quita a cada usuario el menú contextual que puso la app.
  - El [AppImage](https://github.com/AppImage/appimagetool), sin `appimagetool`: una imagen `squashfs` (de [squashfs-tools](https://github.com/plougher/squashfs-tools), comprimida con [zstd](https://github.com/facebook/zstd)) pegada al arranque [type2-runtime](https://github.com/AppImage/type2-runtime), fijado por su suma. Ese arranque no necesita `libfuse2`. `AppRun` abre la app o, si el primer argumento es `pdf-epub`, la orden.
  - El `.tar.gz`, con el archivo `instalacion` en `tar.gz`.
- Cada paquete lleva el archivo `instalacion` (`deb`, `rpm` o `tar.gz`) junto al ejecutable; el [AppImage](https://github.com/AppImage/appimagetool) se reconoce por `$APPIMAGE`.

### Android

- `android/construir-apk.sh [--variante github|play] [arm64-v8a|x86_64]` construye el APK **sin [Gradle](https://github.com/gradle/gradle) ni [AndroidX](https://github.com/androidx/androidx)**, con las herramientas del SDK y del [NDK](https://github.com/android/ndk) de Android:
  1. `cargo ndk` ([cargo-ndk](https://github.com/bbqsrc/cargo-ndk), 4.1.2) compila `libpdfepub.so` con el perfil `android` (`opt-level = "s"`, para que ocupe menos) y se le añaden `libpdfium.so` y `libonnxruntime.so`.
  2. `aapt2` compila los recursos (el icono adaptativo y el de las notificaciones) y enlaza el manifiesto, que lleva la versión (`versionCode` = mayor·10000 + menor·100 + parche). Mínimo Android 9 (SDK 28), objetivo Android 16 (SDK 36).
  3. `javac` compila las tres clases de [Java](https://github.com/openjdk/jdk) y `d8` las pasa a `classes.dex`; un pequeño script de [Python](https://github.com/python/cpython) los añade al APK junto con las bibliotecas, **sin comprimir** (`extractNativeLibs="false"`), para cargarlas directamente desde el APK.
  4. `zipalign -P 16` alinea a 16 KB (lo exige Android 15 y posteriores) y [apksigner](https://android.googlesource.com/platform/tools/apksig) firma con la clave de la app (`PDF_EPUB_KEYSTORE` y su contraseña, fuera del repositorio) o, solo para probar, con la de depuración, y lo avisa.
- Los modelos del OCR van en los *assets* y la actividad los copia a la carpeta de la app la primera vez. El APK de arm64 ronda los 64 MB: [ONNX Runtime](https://github.com/microsoft/onnxruntime) ocupa unos 36 MB sin comprimir.
- La capa de [Java](https://github.com/openjdk/jdk) es muy pequeña: `MainActivity` (la actividad de [Slint](https://github.com/slint-ui/slint): selectores de archivos y carpetas, permiso «Acceso a todos los archivos», abrir EPUB y portapapeles), `ServicioConversion` (servicio en primer plano con la notificación de progreso y «Cancelar») y `ProveedorArchivos` (da a otra app, el lector, una dirección `content://` de un EPUB, solo de lectura). **[Java](https://github.com/openjdk/jdk) nunca llama a [Rust](https://github.com/rust-lang/rust):** guarda lo que llega (los PDF de «Abrir con» o «Compartir», lo elegido, el «Cancelar» de la notificación) y un temporizador de [Rust](https://github.com/rust-lang/rust) lo recoge cada 300 ms. [Rust](https://github.com/rust-lang/rust) sí llama a [Java](https://github.com/openjdk/jdk) por JNI.
- La variante `play` quita del manifiesto las líneas marcadas `VARIANTE-GITHUB` (el permiso de todos los archivos, internet y la instalación de paquetes) y se compila sin el actualizador. Es solo el esqueleto: de momento solo se publica la variante de GitHub.

### Integración continua (`.github/workflows/`)

| Flujo | Cuándo | Qué hace |
|---|---|---|
| `pruebas.yml` | En cada *push* y *pull request* | `cargo clippy` con avisos como errores, `cargo test --workspace`, y convierte los dos PDF de `tests/corpus` con la orden y los valida con [EPUBCheck](https://github.com/w3c/epubcheck) |
| `compilar.yml` | Con una etiqueta `v*` o a mano | Compila y empaqueta Windows, Linux y Android; prueba cada paquete; y, si hay etiqueta, publica |

`compilar.yml`, en detalle: compila Windows en `windows-2025`, Linux en un contenedor de AlmaLinux 9 y Android en Ubuntu con el [NDK](https://github.com/android/ndk) de la imagen; prueba cada paquete (ver *Pruebas*); y el trabajo `publicar` comprueba que la etiqueta coincide con la versión de `Cargo.toml` y que están los siete archivos, genera `INSTALAR-<versión>` (en `.md` y `.txt`, en los tres idiomas, sustituyendo `{VERSION}` en la plantilla), calcula `SHA256SUMS.txt`, hace la atestación de procedencia con [actions/attest-build-provenance](https://github.com/actions/attest-build-provenance) (solo si el repositorio es público), firma cada archivo con [minisign](https://github.com/jedisct1/minisign) y comprueba cada firma con la clave pública que lleva la app (la lee de `actualizador.rs`), y crea la Release con las notas de la sección de esa versión de `CHANGELOG.md`. Mientras el repositorio es privado, la Release sale **en borrador**. Los *secrets* que necesita son `MINISIGN_SECRET_KEY`, `MINISIGN_PASSWORD`, `ANDROID_KEYSTORE` y `ANDROID_KEYSTORE_PASSWORD`.

## 🧪 Pruebas

| Qué | Cómo |
|---|---|
| Pruebas de [Rust](https://github.com/rust-lang/rust) | `cargo test --workspace` y `cargo clippy --locked --workspace --all-targets -- -D warnings`, en cada *push* (`pruebas.yml`). Cubren la maquetación, la detección de idioma, la configuración, la instancia única, la integración con el sistema y el actualizador. La interfaz se prueba con el backend de pruebas de [Slint](https://github.com/slint-ui/slint), que simula clics |
| Corpus y [EPUBCheck](https://github.com/w3c/epubcheck) | `tests/corpus` tiene dos PDF públicos (*El Quijote*, uno con texto y otro escaneado, para el OCR). `pruebas.yml` los convierte y los valida con [EPUBCheck](https://github.com/w3c/epubcheck) (`herramientas/validar-epub.sh`): sin errores ni avisos. En el desarrollo, además, hay un corpus privado de unas decenas de PDF (novelas, ensayos, artículos, cómics, revistas, escaneados) que no se publica: cada cambio de maquetación se comprueba con todos, y los EPUB se revisan a mano en un lector como [Calibre](https://github.com/kovidgoyal/calibre) |
| Autoprueba de la app | Con `PDF_EPUB_AUTOPRUEBA=<carpeta>`, la app convierte lo que se le pasa, hace capturas, guarda el resumen y se cierra sola. Es lo que usan las pruebas de los paquetes |
| Windows | `packaging/windows/probar.ps1`, en Windows Server 2022 (la base de Windows 10) y 2025 (la de Windows 11): instala en silencio, comprueba el menú contextual y «Abrir con», convierte con la orden y con la app, simula la actualización como la app, rechaza instalar una versión anterior, desinstala sin dejar nada y prueba la portable |
| Linux | `packaging/linux/probar.sh`, en contenedores de Ubuntu 22.04, 24.04 y 26.04, Debian 12 y 13, AlmaLinux 9 y 10, Fedora, openSUSE Tumbleweed y Arch (esta, solo con el [AppImage](https://github.com/AppImage/appimagetool)): instala el paquete, comprueba que no falta ninguna biblioteca, convierte, abre la ventana (en X11 y en Wayland, donde la distribución lo permite), mira el menú contextual y desinstala sin dejar nada. En local, `packaging/linux/probar-en-contenedores.sh` hace lo mismo con [podman](https://github.com/containers/podman) |
| Android | `android/probar-emulador.sh`, en un emulador de Android 15: instala el APK, da el permiso, abre con «Abrir con» un PDF con texto y otro escaneado y espera a sus EPUB |
| Actualizador | `herramientas/probar-actualizacion.sh linux\|android\|deb\|rpm\|windows [--manipular]`: ver *El actualizador por dentro* |
| Cancelar | El ejemplo `cancelar` cancela una conversión a los N segundos y mide cuánto tarda en parar (menos de 1 s con OCR) |

El resultado de una versión nunca se da por bueno hasta que pasan todas las pruebas de los paquetes: `publicar` depende de ellas.

Herramientas de desarrollo en `crates/nucleo/examples/`: `volcar` (las líneas de unas páginas con su tamaño, estilo y posición), `cajas` (cajas de página y matrices de las imágenes), `ocr_lineas` y `ocr_cer` (lo que lee el OCR y su tasa de error por carácter), `crear_escaneado` (hace un PDF «escaneado» a partir de otro), `montaje` (hojas de contactos de imágenes) y `cancelar`.

## 🔁 El actualizador por dentro

Está en `crates/app/src/actualizador.rs` (sin interfaz) y `actualizaciones.rs` (ventana e instalación de cada sistema). Va en la característica `actualizador`.

1. **Cómo está instalada la app** (`paquete.rs`): el archivo `instalacion` junto al ejecutable dice `instalador`, `portable`, `deb`, `rpm` o `tar.gz`; el [AppImage](https://github.com/AppImage/appimagetool) se reconoce por `$APPIMAGE`; Android, por serlo. Sin ese archivo (compilada a mano) solo avisa. De eso salen el nombre del archivo a descargar y si el menú contextual viene activado.
2. **Buscar.** Al abrir, si «Buscar actualizaciones al abrir» está activado y han pasado 24 horas desde la última búsqueda con respuesta, busca a los 3 segundos, sin retrasar la ventana (`actualizaciones.txt`, en la carpeta de configuración, guarda cuándo se buscó y qué versión se abrió la última vez). «Buscar ahora» busca siempre y dice lo que encuentra. La búsqueda es un `GET` a `https://api.github.com/repos/danimagan/pdf-epub/releases/latest` con el agente `pdf-epub/<versión>`. Un `404` (no hay ninguna Release publicada) cuenta como «al día»; sin conexión, no se dice nada.
3. **Leer la respuesta.** Se ignoran los archivos cuya dirección no empiece por `https://github.com/danimagan/pdf-epub/releases/download/`, o con rutas en el nombre. La versión tiene que ser `X.Y.Z` con solo cifras ASCII. Se buscan por su nombre exacto el archivo de este sistema, su `.minisig` y `SHA256SUMS.txt`; si falta alguno, no se puede actualizar solo y «Descargar» abre la página de la Release.

   | Instalación | Archivo |
   |---|---|
   | Windows, instalador | `pdf-epub-<v>-windows-x64-instalador.exe` |
   | Linux, `.deb` | `pdf-epub_<v>_amd64.deb` |
   | Linux, `.rpm` | `pdf-epub-<v>-1.x86_64.rpm` |
   | Linux, [AppImage](https://github.com/AppImage/appimagetool) | `pdf-epub-<v>-x86_64.AppImage` |
   | Android | `pdf-epub-<v>-android-arm64.apk` |

   El `.zip` portable y el `.tar.gz` no se actualizan solos.
4. **Descargar y comprobar.** Primero se leen `SHA256SUMS.txt` (como mucho 64 KB) y la firma (4 KB); la firma tiene que decodificar y su comentario firmado tiene que llevar `file:<nombre>` de este archivo. Después se descarga el archivo (como mucho 1 GB) a `<archivo>.part` calculando a la vez su SHA-256 y el BLAKE2b que firma [minisign](https://github.com/jedisct1/minisign), con avance y Cancelar. Solo si **coinciden la suma, la firma (con la clave pública `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`) y el nombre**, se renombra; si no, se borra todo. La descarga va a la caché del usuario (`%LOCALAPPDATA%\pdf-epub\actualizacion` en Windows, `~/.cache/pdf-epub/actualizacion` en Linux, la carpeta de la app en Android) y solo guarda la última.
5. **Instalar**, si no hay una conversión en marcha (si la hay, espera a que termine):
   - **Windows:** lanza el instalador con `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /REABRIR=1 /LANG=<es|ca|en>` y se cierra. El instalador espera a que la app termine (por el *mutex*), instala encima y, con `/REABRIR=1`, la vuelve a abrir.
   - **Linux, `.deb` y `.rpm`:** el gestor de paquetes con [polkit](https://github.com/polkit-org/polkit) (`pkexec`, por su ruta completa, porque no usa el `PATH` del usuario): `apt-get install`, `dnf install -y` o `zypper --non-interactive install --allow-unsigned-rpm` y, si no hay ninguno, `rpm -U --nosignature`. Los paquetes no llevan firma de `rpm`: su autenticidad ya se ha comprobado con la suma y la firma [minisign](https://github.com/jedisct1/minisign). Como `root` no se usa `pkexec`. Si se cierra la ventana de la contraseña (`pkexec` da 126), se toma como cancelado.
   - **Linux, [AppImage](https://github.com/AppImage/appimagetool):** copia el archivo nuevo junto al viejo, como `.pdf-epub-actualizacion.part` con permisos `755`, y lo renombra encima. Después se abre el nuevo, sin las variables del [AppImage](https://github.com/AppImage/appimagetool) viejo (`APPIMAGE`, `APPDIR`, `ARGV0`, `OWD`).
   - **Android:** abre el instalador del sistema. La primera vez abre «Instalar apps desconocidas» y sigue sola al volver. Si se cierra el instalador sin instalar, «Actualizar» lo abre otra vez sin descargar de nuevo.
6. **Después.** Al abrirse la versión nueva, dice «Actualizada a la versión X» (en verde, con «Novedades»).

**Pruebas del actualizador.** Ocho pruebas automáticas (versiones, respuestas raras o manipuladas de GitHub, nombres con rutas, sumas, firmas y cada cuánto buscar) y una más, marcada como ignorada (`--ignored`), contra el GitHub de verdad (la última Release del repositorio de [Slint](https://github.com/slint-ui/slint), solo para comprobar el HTTPS y la lectura). De punta a punta, `herramientas/probar-actualizacion.sh` usa un servidor que imita a GitHub (`herramientas/servidor-actualizaciones.py`, solo en `127.0.0.1`) y una clave [minisign](https://github.com/jedisct1/minisign) de usar y tirar: compila la app con la característica `pruebas-actualizacion` (que cambia, al compilar, de dónde se descarga y con qué clave se comprueba: `PDF_EPUB_PRUEBAS_URL` y `PDF_EPUB_PRUEBAS_CLAVE`) y la versión 0.9.0 busca, descarga, comprueba e instala la 0.9.1 y abre la nueva; con `--manipular`, el servidor cambia un byte del archivo y la app tiene que rechazarlo y dejar la versión vieja. Se prueba con el [AppImage](https://github.com/AppImage/appimagetool), el `.deb` (Ubuntu), el `.rpm` (Fedora), el instalador de Windows y el APK en el emulador.

## 🧠 Decisiones importantes y su porqué

| Decisión | Por qué |
|---|---|
| **[Rust](https://github.com/rust-lang/rust)** para el núcleo y la interfaz | Ejecutable nativo sin intérprete ni máquina virtual, arranque en milisegundos, paralelismo seguro y el mismo núcleo para Windows, Linux y Android. La orden de terminal pesa unos 2,4 MB |
| **[PDFium](https://pdfium.googlesource.com/pdfium/)** para leer los PDF | Es el lector de Chromium; da el texto con posición, tamaño y estilo, las imágenes, los marcadores y los metadatos, y renderiza páginas. Licencia BSD, con binarios para las tres plataformas. Otras bibliotecas de PDF con licencia AGPL obligarían a que la app también lo fuera |
| **EPUB escrito a mano** (ZIP y XML propios, sin una biblioteca de EPUB) | Control total de la portada, el índice, la *page-list*, las notas y el CSS, y casi no pesa |
| **OCR propio sobre `ort`** y no una biblioteca de OCR ya hecha | Una biblioteca de OCR añadía unas 248 dependencias y 11 MB; el OCR propio sube el ejecutable de 1,9 a 2,35 MB y da la misma precisión. `ort` va en `load-dynamic` y sin descargas: usa el [ONNX Runtime](https://github.com/microsoft/onnxruntime) oficial de Microsoft, no el de otro distribuidor |
| **[PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny** | En la comparativa (13 páginas de prosa) dio un 0,32 % de error por carácter, el doble de rápido (0,54 s por página) y la mitad de peso (6 MB) que PP-OCRv5 *mobile* con el reconocedor latino, con una precisión equivalente en la práctica |
| **[ONNX Runtime](https://github.com/microsoft/onnxruntime) completo** y no [tract](https://github.com/sonos/tract) ([Rust](https://github.com/rust-lang/rust) puro) | [tract](https://github.com/sonos/tract) no sabe analizar la operación `Resize` de los detectores. Pesa más (35 MB en Linux, 21 en Windows y unos 18 por arquitectura en Android), pero es más sencillo y robusto |
| **OCR siempre dentro del paquete** | Para que todo funcione sin conexión desde el primer momento, aunque el instalador y el APK crezcan. Solo se carga si hace falta |
| **Idioma detectado por palabras funcionales** y no con un modelo estadístico | Acierta en todos los PDF de prueba y el ejecutable pasa de 16 MB a 1,9 MB |
| **Modo automático por documento y por página** | Los libros de texto fluyen; los cómics y los mapas van como imagen; los escaneados con prosa pasan por el OCR; y dentro de un libro, las láminas y los dibujos se quedan como imagen (un cariotipo que el OCR leía como «1111») |
| **`.epub.part` y renombrado** | Cancelar o fallar nunca deja un EPUB a medias, y el PDF no se toca |
| **Sin preguntas durante una conversión** | Todo sale de la configuración guardada: así vale igual desde la ventana, el menú contextual y «Abrir con» |
| **Configuración en un `config.toml` escrito a mano** | Solo hay claves con números y booleanos: no hace falta una biblioteca de TOML, y un valor raro se ignora |
| **Una sola ventana** con un puerto local y clave aleatoria, y un archivo de bloqueo | Con el menú contextual, Windows abre un proceso por archivo y todos a la vez; la principal es la que bloquea `instancia.bloqueo` y las demás le pasan sus archivos en cuanto escucha. Sin la clave, el mensaje se ignora |
| **Estilo de cada sistema:** Fluent en Windows y Linux, Material en Android | Que la app parezca de la casa. En Linux se usa Fluent y no [Qt](https://code.qt.io/cgit/qt/qtbase.git/): el estilo `qt` de [Slint](https://github.com/slint-ui/slint) necesita las bibliotecas de [Qt](https://code.qt.io/cgit/qt/qtbase.git/) al ejecutar, y la app tiene que funcionar igual en un [AppImage](https://github.com/AppImage/appimagetool), un `.deb` o la portable, en cualquier escritorio |
| **[Slint](https://github.com/slint-ui/slint)**, la misma interfaz en las tres plataformas | Nativo en [Rust](https://github.com/rust-lang/rust), ligero (sin navegador), accesible y con Android en [Rust](https://github.com/rust-lang/rust). La licencia *royalty-free* de [Slint](https://github.com/slint-ui/slint) solo pide indicar su uso, y «Acerca de» lleva `AboutSlint`; la app sigue siendo MIT |
| **Android con [Java](https://github.com/openjdk/jdk) mínimo y sin [Gradle](https://github.com/gradle/gradle)** | Solo se necesita [Java](https://github.com/openjdk/jdk) para lo que solo existe en la API de Android (intents, permisos, notificaciones, servicio). Construir con las herramientas del SDK mantiene el APK pequeño y el proceso reproducible |
| **«Acceso a todos los archivos» en Android** (con carpeta de reserva) | Al abrir un PDF desde otra app, Android da permiso para leerlo, no para escribir en su carpeta. Con ese permiso el EPUB va junto al PDF; sin él, a `Download/pdf-epub/` |
| **[minisign](https://github.com/jedisct1/minisign) además de SHA-256**, y el nombre del archivo dentro del comentario firmado | La suma va en la misma Release y no demuestra nada si alguien la manipula; la firma, con la clave fuera de GitHub, sí. El nombre firmado evita que valga un archivo auténtico de otra versión |
| **[ureq](https://github.com/algesten/ureq) con [rustls](https://github.com/rustls/rustls) y [ring](https://github.com/briansmith/ring)** y las raíces de [webpki-roots](https://github.com/rustls/webpki-roots) | Cliente HTTPS pequeño, sin [OpenSSL](https://github.com/openssl/openssl) ni [CMake](https://github.com/Kitware/CMake) ([aws-lc-rs](https://github.com/aws/aws-lc-rs) necesitaría [CMake](https://github.com/Kitware/CMake) y C++ para Android y Windows). Lo que se instala no se fía de TLS, sino de la firma |
| **Compilar en AlmaLinux 9** | Con glibc 2.34, el paquete vale en cualquier distribución desde Ubuntu 22.04 y Debian 12 |
| **[AppImage](https://github.com/AppImage/appimagetool) con `type2-runtime`** | No necesita `libfuse2`, que muchas distribuciones ya no traen |
| **Instalador de Windows por usuario** | Sin permisos de administrador y con el registro de `HKCU` para el menú contextual |
| **Los textos que se añaden al EPUB, en el idioma del libro** | El lector (con su diccionario y sus guiones) y el libro tienen que coincidir, aunque la interfaz esté en otro idioma |
| **Errores del núcleo traducidos** | Cada error tiene su texto en los tres idiomas: no sale castellano con la interfaz en catalán o en inglés |

## 📄 Licencias

La app es [MIT](../LICENSE). Las bibliotecas de terceros y sus licencias están en el [README](../README.md#-créditos-y-bibliotecas-de-terceros); las claves y la publicación, en [SECURITY.md](../SECURITY.md).
