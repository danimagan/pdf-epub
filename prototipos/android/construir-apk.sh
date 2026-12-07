#!/usr/bin/env bash
# Construye el APK del prototipo sin Gradle: cargo-ndk + javac + d8 + aapt2 + zipalign + apksigner.
# Uso: ./construir-apk.sh <carpeta con pdfium-android-{arm64,x64}> [abis...]
set -euo pipefail
cd "$(dirname "$0")"
PDFIUM=${1:?falta la carpeta de pdfium}; shift || true
ABIS=${*:-"arm64-v8a x86_64"}
export ANDROID_HOME=${ANDROID_HOME:-$HOME/Android/Sdk}
export ANDROID_NDK_HOME=${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}
export ANDROID_NDK_ROOT=$ANDROID_NDK_HOME
BT=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
JAR=$(ls -d "$ANDROID_HOME"/platforms/android-* | sort -V | tail -1)/android.jar
export ANDROID_JAR=$JAR
OUT=build
rm -rf "$OUT" && mkdir -p "$OUT"/{lib,classes,dex}

# 1. Rust → libpdfepub.so por arquitectura, con libpdfium.so al lado
for abi in $ABIS; do
  cargo ndk -t "$abi" --platform 28 -o "$OUT/lib" build --release
  case $abi in arm64-v8a) p=arm64;; x86_64) p=x64;; esac
  cp "$PDFIUM/pdfium-android-$p/lib/libpdfium.so" "$OUT/lib/$abi/"
  rm -f "$OUT/lib/$abi/libpdfium_render.so"  # pdfium-render también se compila como cdylib; no hace falta
done

# 2. Java → classes.dex
javac -source 17 -target 17 -Xlint:-options -classpath "$JAR" -d "$OUT/classes" \
  $(find android/java -name '*.java')
"$BT/d8" --min-api 28 --lib "$JAR" --output "$OUT/dex" $(find "$OUT/classes" -name '*.class')

# 3. Manifiesto → APK base
"$BT/aapt2" link -o "$OUT/base.apk" --manifest android/AndroidManifest.xml -I "$JAR" \
  --min-sdk-version 28 --target-sdk-version 36

# 4. Añadir classes.dex y las bibliotecas (sin comprimir, para cargarlas desde el APK)
python3 -I - "$OUT" <<'PY'
import sys, zipfile, pathlib
out = pathlib.Path(sys.argv[1])
with zipfile.ZipFile(out / "base.apk", "a") as z:
    z.write(out / "dex/classes.dex", "classes.dex", compress_type=zipfile.ZIP_DEFLATED)
    for so in sorted((out / "lib").rglob("*.so")):
        z.write(so, "lib/" + so.relative_to(out / "lib").as_posix(), compress_type=zipfile.ZIP_STORED)
PY

# 5. Alinear a 16 KB (exigido por Android 15+) y firmar con la clave de depuración
"$BT/zipalign" -P 16 -f 4 "$OUT/base.apk" "$OUT/alineado.apk"
KS=$HOME/.android/debug.keystore
[ -f "$KS" ] || { mkdir -p "$(dirname "$KS")"; keytool -genkeypair -keystore "$KS" -storepass android \
  -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
  -dname "CN=Android Debug,O=Android,C=US" >/dev/null; }
"$BT/apksigner" sign --ks "$KS" --ks-pass pass:android --out "$OUT/pdf-epub-prototipo.apk" "$OUT/alineado.apk"
ls -la "$OUT/pdf-epub-prototipo.apk"
