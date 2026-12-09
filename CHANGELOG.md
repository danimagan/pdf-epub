**Castellano** · [Català](CHANGELOG_ca.md) · [English](CHANGELOG_en.md)

# 📝 Registro de cambios

Todos los cambios importantes de **Conversor PDF a EPUB** (**pdf->epub**) se anotan aquí. El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [1.0.0] - sin publicar

Primera versión pública: convierte PDF a EPUB 3 sin conexión en Windows, Linux y Android.

### 📚 Conversión

- Convierte un PDF, varios o una carpeta (con o sin subcarpetas) sin hacer ninguna pregunta. El EPUB se guarda junto al PDF y con su nombre (`Mi libro.pdf` → `Mi libro.epub`) y, si ya existe, se deja, se sustituye o se crea `Mi libro (2).epub`, según se elija.
- Lee los PDF con [PDFium](https://pdfium.googlesource.com/pdfium/): texto con su tamaño, negrita y cursiva, imágenes, marcadores y metadatos.
- **EPUB 3** con índice navegable anidado (`nav.xhtml`), `toc.ncx` para lectores antiguos, puntos de referencia, portada marcada como tal, *page-list* con las páginas del original y metadatos de título, autor, idioma y accesibilidad. Los EPUB de las pruebas pasan [EPUBCheck](https://github.com/w3c/epubcheck) 5.4.0 sin errores ni avisos.
- **Maquetación de libro:** párrafos que fluyen también entre páginas, palabras partidas con guion unidas, cabeceras, pies y números de página fuera, cursivas y negritas, títulos por el tamaño de la letra, partes y capítulos, índices impresos con cada entrada enlazada, glosarios que no se vuelven capítulos, separadores de escena y texto centrado.
- **Capítulos e índice** a partir de los marcadores del PDF (con todos sus niveles), de los títulos detectados o, si no hay ni una cosa ni otra, de tramos de páginas. Cada capítulo empieza en página nueva y los grandes se parten en archivos de unos 100 KB.
- **Notas al pie emergentes** (o enlaces normales, si se prefiere).
- **Imágenes** en su sitio y con su orientación, en cuatro niveles de calidad; sin ellas, un EPUB solo de texto. Las **tablas y los dibujos vectoriales** van como imagen para que no se descompongan, con su texto como texto alternativo.
- **Maquetación fija** (páginas como imagen) para cómics, revistas y mapas, a mano o en automático cuando el PDF casi no tiene texto.
- **Dos estilos de texto:** clásico (justificado y con sangría) y moderno (párrafos separados, sin sangría).
- **Libros en castellano, catalán e inglés:** el idioma se detecta (o se fija) y decide las reglas de guiones —en catalán, también la ela geminada— y los textos que la app añade al EPUB (Índice, Portada, Página…), que van en el idioma del libro.
- Convertir **no usa la red nunca**. El EPUB se escribe en `<nombre>.epub.part` y se renombra al terminar; el PDF no se modifica. Cancelar para al momento y no deja archivos a medias.
- El mismo PDF da siempre el mismo contenido y el mismo identificador.

### 🔤 OCR

- Reconocimiento de páginas escaneadas sin conexión, con los modelos [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny sobre [ONNX Runtime](https://github.com/microsoft/onnxruntime). El motor y los modelos solo se cargan si hay páginas escaneadas.
- El modo automático distingue un libro escaneado (con OCR, a texto fluido) de un cómic o un mapa (páginas como imagen). En un PDF con texto, las páginas escaneadas sueltas pasan por el OCR; las láminas, fotos y dibujos se quedan como imagen.
- Tres opciones: OCR solo en páginas sin texto, nunca o siempre (para PDF con el texto estropeado).
- Arreglos de lo que los modelos no saben leer: la `¡` de apertura en castellano y la ela geminada catalana (`l·l`). Reconoce capítulos, partes, títulos en negrita (por el grosor del trazo), párrafos y números romanos de capítulo.
- Varios motores trabajan a la vez según los núcleos del equipo. En las pruebas, el error por carácter fue del 0,08 % en un libro en castellano y del 0,61 % en uno en catalán.
- Si la confianza del OCR es baja, el resumen marca el libro como «Con OCR, revisar».

### 🖥️ App de Windows y Linux

- Interfaz con [Slint](https://github.com/slint-ui/slint) con el estilo de Windows 11 (Fluent), en tema claro u oscuro. Pantallas de Inicio, Convirtiendo y Resumen.
- Arrastrar y soltar, «Elegir PDF…» y «Elegir carpeta…», cola de archivos, progreso por archivo con su fase y total, Cancelar y resumen con tarjetas por estado que filtran la lista. Una sola ventana: lo que llega mientras se convierte se añade a la cola.
- Configuración que se guarda al momento (ver *Configuración* en el [README](README.md#-configuración)) y no pregunta nunca durante una conversión.
- Interfaz en **castellano, catalán e inglés**, con atajos de teclado, lectores de pantalla y ayudas al pasar el ratón. El tamaño del texto sigue el del sistema o se fija entre el 80 y el 225 %.
- **Menú contextual** y **«Abrir con»**: en Windows, en los PDF y en carpetas, fondos de carpeta y unidades (con «Solo esta carpeta» y «Con subcarpetas»), sin permisos de administrador; en Linux, el lanzador del menú de aplicaciones y los menús de [Nautilus](https://gitlab.gnome.org/GNOME/nautilus), [Nemo](https://github.com/linuxmint/nemo) y [Dolphin](https://invent.kde.org/system/dolphin).
- **Modo en segundo plano:** icono junto al reloj con el progreso, aviso del sistema al terminar y cierre automático a los 30 segundos si no se abre la ventana.
- La orden de terminal **`pdf-epub`** con las mismas opciones de conversión, para scripts y pruebas (`--simulacion` dice qué haría sin escribir nada).

### 🤖 App de Android

- La misma interfaz con el estilo Material, para Android 9 o posterior (arm64).
- **«Abrir con» y «Compartir»** con «pdf->epub», uno o varios PDF. La conversión corre en un servicio en primer plano, con notificación de progreso y «Cancelar», y la notificación final abre el EPUB.
- Guarda el EPUB junto al PDF con el permiso «Acceso a todos los archivos» (la app lo pide, con una explicación) y, sin él, en `Download/pdf-epub/`.
- Selectores del sistema para elegir PDF y carpetas, modo en segundo plano, botón de apagado, respeto de la zona segura y del tamaño de letra del sistema, y «Abrir carpeta» con tu gestor de archivos.

### 🔄 Actualizaciones

- La app busca versiones nuevas al abrirse, como mucho una vez al día (se puede desactivar), y con «Buscar ahora». No envía nada tuyo.
- «Actualizar» descarga el archivo y solo lo instala si **coinciden su suma SHA-256 y su firma [minisign](https://github.com/jedisct1/minisign)** (con la clave pública incluida en la app) y el comentario firmado nombra ese mismo archivo. Si no, lo borra y avisa.
- Cada sistema se actualiza a su manera: el instalador de Windows en silencio, el `.deb` y el `.rpm` con el gestor de paquetes (pidiendo la contraseña con [polkit](https://github.com/polkit-org/polkit)), el [AppImage](https://github.com/AppImage/appimagetool) sustituyendo el archivo y Android con el instalador del sistema. Si hay una conversión en marcha, espera a que termine. Al abrirse la versión nueva, dice «Actualizada a la versión X».

### 📦 Paquetes y publicación

- **Windows:** instalador de [Inno Setup](https://github.com/jrsoftware/issrc) por usuario (sin administrador) en castellano, catalán e inglés, que se actualiza encima, no deja bajar de versión sin preguntar y quita el menú contextual al desinstalar; y versión portable en `.zip`.
- **Linux:** `.deb` y `.rpm` (con [nfpm](https://github.com/goreleaser/nfpm)), [AppImage](https://github.com/AppImage/appimagetool) sin necesidad de `libfuse2` y `.tar.gz`, compilados en AlmaLinux 9 para valer en cualquier distribución con glibc 2.34 o posterior.
- **Android:** APK de arm64 firmado con la clave de la app.
- Un flujo de GitHub Actions compila y prueba cada paquete (Windows Server 2022 y 2025, diez distribuciones de Linux y un emulador de Android 15) antes de publicar.
- Cada Release incluye `SHA256SUMS.txt`, una firma [minisign](https://github.com/jedisct1/minisign) de cada archivo, la atestación de procedencia y las instrucciones `INSTALAR-<versión>` en castellano, catalán e inglés.

### 🔒 Seguridad

- Convertir no usa la red; el PDF se trata como entrada no fiable ([PDFium](https://pdfium.googlesource.com/pdfium/) sin JavaScript ni XFA, texto escapado como XML) y no se modifica nunca. Los detalles están en [SECURITY.md](SECURITY.md).
- Las claves de firma no están en el repositorio.

### 📖 Documentación

- README, política de seguridad, registro de cambios y notas técnicas, cada uno en castellano, catalán e inglés.

[1.0.0]: https://github.com/danimagan/pdf-epub/releases/tag/v1.0.0
