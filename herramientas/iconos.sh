#!/usr/bin/env bash
# Descarga los iconos de la interfaz desde sus repositorios oficiales:
#   - Fluent System Icons (microsoft/fluentui-system-icons, MIT) para Windows y Linux → ui/estilos/fluent/iconos/
#   - Material Symbols redondeados (google/material-design-icons, Apache 2.0) para Android → ui/estilos/material/iconos/
# Cada icono se guarda con el nombre que usa la app, igual en los dos estilos.
# Uso: herramientas/iconos.sh   (desde la raíz del repositorio)
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
fluent="$raiz/ui/estilos/fluent/iconos"
material="$raiz/ui/estilos/material/iconos"
mkdir -p "$fluent" "$material"

# nombre en la app | Fluent (nombre, y carpeta si no sale de poner mayúsculas) | Material Symbols
iconos=(
    "configuracion|settings|settings"
    "pdf|document_pdf:Document PDF|picture_as_pdf"
    "carpeta_abierta|folder_open|folder_open"
    "carpeta|folder|folder"
    "cerrar|dismiss|close"
    "cancelar|dismiss_circle|cancel"
    "correcto|checkmark_circle|check_circle"
    "aviso|warning|warning"
    "error|error_circle|error"
    "candado|lock_closed|lock"
    "imagen|image|image"
    "ocr|scan_text|document_scanner"
    "atras|arrow_left|arrow_back"
    "info|info|info"
    "copiar|copy|content_copy"
    "inicio|home|home"
    "libro|book|book_2"
    "en_espera|hourglass_half|hourglass_empty"
    "soltar|arrow_upload|upload"
    "convirtiendo|arrow_sync|sync"
    "abrir|open|open_in_new"
    "actualizar|arrow_download|download"
    "modo|wand|auto_awesome"
    "idioma_libros|translate|translate"
    "calidad|resize_image|photo_size_select_large"
    "portada|book_open|auto_stories"
    "cabeceras|document_header_dismiss|format_clear"
    "notas|comment_note|sticky_note_2"
    "estilo_texto|text_align_justify|format_align_justify"
    "si_existe|document_copy|file_copy"
    "subcarpetas|folder_multiple|folder_copy"
    "menu_contextual|cursor_click|right_click"
    "segundo_plano|eye_off|visibility_off"
    "idioma_app|local_language|language"
    "tema|dark_theme|dark_mode"
    "tamano_texto|text_font_size|format_size"
    "actualizaciones|arrow_sync_circle|update"
    "salir|power|power_settings_new"
)

titulo() { local s="" w; for w in ${1//_/ }; do s+="${s:+ }${w^}"; done; printf '%s' "$s"; }

for fila in "${iconos[@]}"; do
    IFS='|' read -r nombre f m <<<"$fila"
    fn="${f%%:*}"
    if [[ "$f" == *:* ]]; then carpeta="${f#*:}"; else carpeta="$(titulo "$fn")"; fi
    curl -sSfL -o "$fluent/$nombre.svg" \
        "https://raw.githubusercontent.com/microsoft/fluentui-system-icons/main/assets/${carpeta// /%20}/SVG/ic_fluent_${fn}_24_regular.svg"
    curl -sSfL -o "$material/$nombre.svg" \
        "https://raw.githubusercontent.com/google/material-design-icons/master/symbols/web/$m/materialsymbolsrounded/${m}_24px.svg"
    echo "$nombre"
done
