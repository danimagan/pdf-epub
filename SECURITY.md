**Castellano** · [Català](SECURITY_ca.md) · [English](SECURITY_en.md)

# 🔒 Política de seguridad

Esta política vale para **Conversor PDF a EPUB** (**pdf->epub**): la app de Windows, Linux y Android, la orden `pdf-epub` y los paquetes que se publican en [Releases](https://github.com/danimagan/pdf-epub/releases).

## 📌 Versiones con soporte

| Versión | Soporte |
|---|---|
| La última publicada en Releases (`1.0.x`) | ✅ Se corrige |
| Las anteriores | ❌ Actualiza antes de informar |

Solo se corrige la última versión. La app te avisa de las nuevas y se actualiza desde *Configuración › Buscar ahora* (o al abrirla, una vez al día como mucho).

## 📣 Cómo informar de una vulnerabilidad

Avisa **en privado**, nunca en una *issue* pública:

1. Abre la pestaña **Security** del repositorio y pulsa **Report a vulnerability** ([informe privado de GitHub](https://github.com/danimagan/pdf-epub/security/advisories/new)).
2. Cuenta qué ocurre, con qué versión y en qué sistema, y cómo reproducirlo.
3. Si hace falta un PDF para reproducirlo, descríbelo o genera uno pequeño con un script. No adjuntes libros con derechos de autor ni documentos personales.

> [!WARNING]
> No publiques los detalles de un fallo de seguridad en una *issue*, un comentario o una discusión antes de que esté corregido.

No hay ningún correo para este fin: el informe privado de GitHub es el único canal. Cuando el problema se corrija, se publicará una versión nueva y, si procede, un aviso de seguridad en GitHub.

## 🎯 Qué entra en el alcance

| Dentro | Fuera |
|---|---|
| La conversión (`crates/nucleo`), la orden `pdf-epub` y la app (`crates/app`) | Fallos de [PDFium](https://pdfium.googlesource.com/pdfium/), [ONNX Runtime](https://github.com/microsoft/onnxruntime), [Slint](https://github.com/slint-ui/slint) y demás bibliotecas: avisa a sus autores (pero cuéntanos si afectan a esta app) |
| El actualizador y la comprobación de la suma y la firma | El aviso de Windows SmartScreen: es esperable (ver más abajo) |
| Los paquetes de cada Release y el flujo de GitHub Actions que los compila y los firma | Los lectores de EPUB que abren el resultado |
| La integración con el sistema: menú contextual, «Abrir con» y la comunicación entre ventanas | PDF que dan un resultado feo pero no dañan nada: abre una *issue* normal |

## 🧱 Modelo de seguridad

### Convertir no usa la red

El núcleo de conversión no tiene código de red: sus únicas dependencias son [pdfium-render](https://github.com/ajrcarey/pdfium-render), [image](https://github.com/image-rs/image), [zip](https://github.com/zip-rs/zip2) y, para el OCR, [ort](https://github.com/pykeio/ort) en modo `load-dynamic` (sin descargar nada: [ONNX Runtime](https://github.com/microsoft/onnxruntime) y los modelos van dentro del paquete). La red solo la usa el actualizador, para buscar versiones nuevas (como mucho una vez al día) y descargarlas cuando pulsas «Actualizar». En Android, el permiso de internet existe solo para eso.

### Escritura segura y PDF intacto

- El PDF se abre en solo lectura y **no se modifica nunca**.
- El EPUB se escribe primero en `<nombre>.epub.part` y, al terminar, se renombra a `<nombre>.epub`. Si la conversión se cancela o falla, el `.part` se borra: nunca queda un EPUB a medias.
- El destino sale siempre de la ruta del PDF (mismo nombre, otra extensión), nunca de su contenido. Si ya existe un `.epub`, por defecto no se toca (se puede elegir sustituirlo o numerar el nuevo).
- La configuración se guarda con el mismo método: archivo temporal y renombrado.

### Los PDF son entrada no fiable

Un PDF puede estar manipulado para atacar al programa que lo abre. Por eso:

- Se lee con [PDFium](https://pdfium.googlesource.com/pdfium/) (el lector de Chromium) en la compilación de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) **sin JavaScript ni XFA**; la app solo extrae texto, imágenes, marcadores y metadatos, y no ejecuta nada de lo que haya dentro.
- Se comprueba la firma `%PDF-` del archivo, no solo la extensión.
- Todo texto del PDF que acaba en el EPUB se escapa como XML y se le quitan los caracteres de control que XML no admite.
- El tamaño de las imágenes que se dibujan está acotado (escala máxima y un lado máximo en píxeles).
- Un PDF que pide contraseña no se abre ni se le pregunta nada.

> [!NOTE]
> [PDFium](https://pdfium.googlesource.com/pdfium/) no se ejecuta en un proceso aislado (*sandbox*), y la app no pone un límite propio al número de páginas ni al tamaño del PDF: un PDF enorme o malicioso puede gastar mucha memoria o tiempo. Puedes cancelar la conversión en cualquier momento.

### El actualizador solo instala lo auténtico

La app busca la última versión en la API de GitHub y, si hay una nueva, te lo dice. **No instala nada sin que pulses «Actualizar».** Después:

| Comprobación | Qué evita |
|---|---|
| Solo acepta archivos cuya dirección empieza por `https://github.com/danimagan/pdf-epub/releases/download/`, con HTTPS obligatorio, nombres de archivo sin rutas y un máximo de 5 redirecciones | Descargas de otro repositorio o escritura fuera de la carpeta de descargas |
| Tamaños máximos: 4 MB la respuesta de GitHub, 64 KB las sumas, 4 KB la firma y 1 GB el archivo | Respuestas manipuladas que llenen la memoria o el disco |
| La **suma SHA-256** del archivo tiene que coincidir con la de `SHA256SUMS.txt` | Descargas corruptas o cambiadas |
| La **firma [minisign](https://github.com/jedisct1/minisign)** del archivo tiene que ser válida con la clave pública incluida en la app (se comprueba con [minisign-verify](https://github.com/jedisct1/rust-minisign-verify)) | Una Release manipulada aunque alguien cambie también las sumas |
| El comentario firmado tiene que nombrar ese mismo archivo (`file:<nombre>`) | Pasar por bueno un archivo auténtico de otra versión o de otro sistema |
| Si algo falla, se borra la descarga y se avisa en rojo; solo se guarda la última descarga | Dejar archivos dudosos en el disco |
| Durante una conversión no se instala: se espera a que termine | Cortar una conversión a medias |

Además, cada sistema instala a su manera:

- **Windows (instalador):** ejecuta el instalador de [Inno Setup](https://github.com/jrsoftware/issrc) en modo silencioso, que espera a que la app se cierre, instala encima y la vuelve a abrir. Se instala solo para tu usuario, sin permisos de administrador, y no deja bajar de versión sin preguntar.
- **Linux (`.deb` y `.rpm`):** instala con el gestor de paquetes a través de [polkit](https://github.com/polkit-org/polkit) (`pkexec`), que te pide la contraseña en una ventana del sistema; la app nunca la ve.
- **Linux ([AppImage](https://github.com/AppImage/appimagetool)):** copia el archivo nuevo junto al viejo y lo cambia de nombre encima: queda el viejo o el nuevo, nunca uno a medias.
- **Android:** abre el instalador del sistema. Android solo acepta un APK firmado con la misma clave que el ya instalado.
- La versión portable de Windows y el `.tar.gz` de Linux **no se actualizan solos**: solo te avisan.

La comprobación de la suma y la firma no depende de HTTPS: aunque alguien interceptara la conexión, un archivo que no esté firmado con la clave del proyecto no se instala.

### Publicación y cadena de suministro

- Las Releases las genera un flujo de GitHub Actions ([`compilar.yml`](.github/workflows/compilar.yml)) cuando se sube una etiqueta `vX.Y.Z`. Solo se publica si pasan antes las pruebas de cada paquete en Windows Server 2022 y 2025, en diez distribuciones de Linux y en un emulador de Android. Los permisos de escritura (`contents`, `id-token`, `attestations`) los tiene solo el trabajo que publica.
- Cada Release incluye `SHA256SUMS.txt`, una firma [minisign](https://github.com/jedisct1/minisign) `<archivo>.minisig` de cada archivo (comprobada en el propio flujo con la clave pública de la app) y, con el repositorio público, una **atestación de procedencia** de cada archivo con [actions/attest-build-provenance](https://github.com/actions/attest-build-provenance), que se comprueba con la [CLI de GitHub](https://github.com/cli/cli) (ver *Comprobar la descarga* en el [README](README.md#-comprobar-la-descarga)).
- Todo lo externo que se incluye va con una **versión y una suma SHA-256 fijadas** en los scripts, y se rechaza si no coinciden: [PDFium](https://pdfium.googlesource.com/pdfium/) (compilado por [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries), cuya atestación se ha verificado), [ONNX Runtime](https://github.com/microsoft/onnxruntime) (el paquete oficial de Microsoft, no el de otros distribuidores), los modelos de [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR), [nfpm](https://github.com/goreleaser/nfpm), el arranque de [AppImage](https://github.com/AppImage/appimagetool) y [EPUBCheck](https://github.com/w3c/epubcheck).
- `Cargo.lock` está en el repositorio y el flujo compila con `--locked`. [ort](https://github.com/pykeio/ort) está fijado a un *commit* revisado. Las dependencias nuevas se revisan antes de añadirlas: su código de compilación, sus descargas y su acceso a credenciales, sin ejecutarlas.
- La integración con el sistema (registro de Windows, scripts y menús de los gestores de archivos de Linux) se escribe solo en la parte de tu usuario; se quita al desinstalar y, el menú contextual, también al desactivar la opción.
- Para que haya una sola ventana, las instancias de la app se hablan por `127.0.0.1` con una clave aleatoria que solo lee tu usuario; un mensaje sin esa clave se ignora.

### Las claves

| Clave | Para qué | Dónde está |
|---|---|---|
| Clave secreta de [minisign](https://github.com/jedisct1/minisign) (Ed25519, con contraseña) | Firmar cada archivo de las Releases | En un *secret* de GitHub Actions y en una copia del autor fuera del repositorio |
| Clave pública de [minisign](https://github.com/jedisct1/minisign) | Comprobar las firmas | Dentro de la app y en el README |
| Almacén de claves del APK | Firmar el APK de Android | En un *secret* de GitHub Actions y en una copia del autor fuera del repositorio |

**Ninguna clave secreta está en el repositorio** (`*.key` y `*.keystore` están en `.gitignore`). El flujo escribe la clave a un archivo que solo lee su usuario y lo borra al terminar. Como la clave pública va dentro de la app, cambiar de clave exigiría instalar a mano una versión nueva; y sin la clave del APK, los móviles no aceptarían actualizaciones.

### Lo que no cubre

- **El instalador de Windows no lleva firma de código** de una autoridad comercial: Windows SmartScreen avisa de que «no es de uso común». Comprueba la suma y la firma antes de abrirlo.
- **Los `.rpm` no llevan firma de `rpm`**: su autenticidad la dan la suma, la firma [minisign](https://github.com/jedisct1/minisign) y la atestación. Por eso en openSUSE hay que instalar con `--allow-unsigned-rpm`.
- **En Android** se necesita permitir «Instalar apps desconocidas» y, para guardar el EPUB junto al PDF, «Acceso a todos los archivos». La app usa ese permiso solo para leer los PDF que le das y escribir los EPUB; sin él, escribe en `Download/pdf-epub/`.

Gracias por ayudar a que la app sea más segura.
