[Castellano](CHANGELOG.md) · **Català** · [English](CHANGELOG_en.md)

# 📝 Registre de canvis

Els canvis de cada versió del **Conversor PDF a EPUB** (**pdf->epub**). El format segueix [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) i les versions, [Versionat Semàntic](https://semver.org/lang/ca/).

## [1.0.1] - 2026-12-10

### 🔄 Canvis

- **Idioma:** l'instal·lador de Windows ja no pregunta l'idioma: fa servir el de Windows (castellà, català o anglès; amb qualsevol altre, anglès). L'app segueix el sistema amb la mateixa regla a Windows, Linux i Android: amb un idioma que no sigui cap dels tres, ara surt en anglès (abans, en castellà). L'idioma de l'app només es canvia a *Configuració › Aplicació › Idioma*.
- **Windows:** en instal·lar o reinstal·lar (també a sobre d'una versió anterior), l'app torna a l'idioma del sistema, encara que abans se n'hagués triat un altre a Configuració. En actualitzar-se des de la mateixa app, conserva l'idioma triat.

### ✨ Novetats

- **Windows i Linux:** les tecles `RePàg` i `AvPàg` desplacen una pàgina les pantalles llargues (Configuració, Quant a i les llistes de Convertint i del resum), a més de la roda del ratolí i la barra de desplaçament.

### 🐛 Correccions

- **Linux:** arrossegar i deixar anar fitxers i carpetes a la finestra també funciona a [Wayland](https://gitlab.freedesktop.org/wayland/wayland), la sessió per defecte de GNOME i KDE Plasma a Ubuntu, Fedora, AlmaLinux, Debian… Abans només funcionava a [X11](https://gitlab.freedesktop.org/xorg/lib/libx11). Val per a tots els paquets de Linux (`.deb`, `.rpm`, [AppImage](https://github.com/AppImage/AppImageSpec) i `.tar.gz`).
- **Windows:** a l'última pàgina de l'instal·lador, el botó «Finalitza» queda a la cantonada inferior dreta (abans quedava desplaçat, amb un buit a la seva dreta).

## [1.0.0] - 2026-12-09

Primera versió pública: converteix PDF a EPUB 3 sense connexió a Windows, Linux i Android.

### ✨ Novetats

- **Conversió sense preguntes i sense xarxa:** un PDF, diversos o una carpeta (amb subcarpetes o sense). L'EPUB es desa al costat del PDF i amb el seu nom; si ja existeix, es deixa, se substitueix o es crea `Llibre (2).epub`. El PDF no es modifica mai i cancel·lar no deixa fitxers a mitges.
- **EPUB 3** amb portada, índex navegable, capítols, paràgrafs que flueixen entre pàgines, cursives i negretes, imatges, notes al peu emergents i números de pàgina de l'original; sense capçaleres, peus ni números de pàgina. Els EPUB de les proves passen [EPUBCheck](https://github.com/w3c/epubcheck) sense errors ni avisos.
- **OCR sense connexió** de les pàgines escanejades, amb els models [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny de [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) sobre [ONNX Runtime](https://github.com/microsoft/onnxruntime). Si té dubtes, el resum marca el llibre com a «Amb OCR, cal revisar».
- **Pàgines com a imatge** per a còmics, revistes i mapes, a mà o en automàtic.
- **Llibres en castellà, català i anglès:** l'idioma decideix els guionets (en català, també la ela geminada) i els textos que s'afegeixen a l'EPUB.
- **App** amb [Slint](https://github.com/slint-ui/slint) en castellà, català i anglès, amb tema clar o fosc: arrossegar i deixar anar, cua, progrés, Cancel·la i resum amb targetes; menú contextual i «Obre amb» a Windows i Linux; «Obre amb» i «Comparteix» a Android; mode en segon pla; i l'ordre de terminal `pdf-epub`.
- **Actualitzacions:** l'app cerca versions noves com a molt un cop al dia i només n'instal·la una si coincideixen la seva suma SHA-256 i la seva signatura [minisign](https://github.com/jedisct1/minisign).
- **Paquets:** instal·lador de Windows ([Inno Setup](https://github.com/jrsoftware/issrc), sense administrador) i `.zip` portable; `.deb`, `.rpm`, [AppImage](https://github.com/AppImage/AppImageSpec) i `.tar.gz` per a Linux amb glibc 2.34+; APK per a Android 9+ (arm64). Cada Release porta `SHA256SUMS.txt`, una signatura [minisign](https://github.com/jedisct1/minisign) de cada fitxer i l'atestació de procedència.

[1.0.1]: https://github.com/danimagan/pdf-epub/releases/tag/v1.0.1
[1.0.0]: https://github.com/danimagan/pdf-epub/releases/tag/v1.0.0
