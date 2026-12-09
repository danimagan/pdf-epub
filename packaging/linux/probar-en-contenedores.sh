#!/usr/bin/env bash
# Prueba los paquetes de dist/ en contenedores (podman) de cada distribución, como hace GitHub Actions:
#
#   packaging/linux/probar-en-contenedores.sh [imagen...]
#
# Sin imágenes, todas: .deb en Ubuntu 22.04, 24.04 y 26.04 y Debian 12 y 13; .rpm en AlmaLinux 9 y 10, Fedora y
# openSUSE Tumbleweed; el AppImage en todas y en Arch, y el .tar.gz en Ubuntu 22.04. Los paquetes tienen que estar
# compilados en AlmaLinux 9 (packaging/linux/compilar-almalinux.sh), si no, no arrancan en las distribuciones viejas.
set -uo pipefail
cd "$(dirname "$0")/../.."
IMAGENES=("$@")
[ ${#IMAGENES[@]} -gt 0 ] || IMAGENES=(ubuntu:22.04 ubuntu:24.04 ubuntu:26.04 debian:12 debian:13 almalinux:9
                                     almalinux:10 fedora:latest opensuse/tumbleweed archlinux:latest)
REGISTRO=/tmp/pdf-epub-contenedores
mkdir -p "$REGISTRO"
resumen=""
for imagen in "${IMAGENES[@]}"; do
    case "$imagen" in
        ubuntu*|debian*) tipo=deb ;;
        archlinux*) tipo="" ;;
        *) tipo=rpm ;;
    esac
    case "$imagen" in
        opensuse/*) completa="registry.opensuse.org/$imagen" ;;
        fedora*) completa="registry.fedoraproject.org/$imagen" ;;
        *) completa="docker.io/library/$imagen" ;;
    esac
    pruebas="packaging/linux/probar.sh preparar"
    if [ -n "$tipo" ]; then
        pruebas+=" && packaging/linux/probar.sh paquete $tipo"
        pruebas+=" && { packaging/linux/probar.sh wayland pdf-epub-app || exit 1; }"
    fi
    pruebas+=" && packaging/linux/probar.sh appimage"
    [ "$imagen" = ubuntu:22.04 ] && pruebas+=" && packaging/linux/probar.sh targz"
    [ -n "$tipo" ] && pruebas+=" && packaging/linux/probar.sh desinstalar $tipo"
    registro="$REGISTRO/${imagen//[:\/]/-}.log"
    echo "== $imagen ($registro)"
    if podman run --rm -v "$PWD:/src:ro,Z" -w /src "$completa" bash -c "$pruebas" > "$registro" 2>&1; then
        resumen+="✅ $imagen"$'\n'
    else
        resumen+="❌ $imagen: $(grep -m1 'FALLO' "$registro" || tail -1 "$registro")"$'\n'
    fi
    grep -E '^(✅|⚪|❌)' "$registro"
done
printf '\n%s' "$resumen"
