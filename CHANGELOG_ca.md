[Castellano](CHANGELOG.md) · **Català** · [English](CHANGELOG_en.md)

# 📝 Registre de canvis

Tots els canvis importants de **Conversor PDF a EPUB** (**pdf->epub**) s'anoten aquí. El format segueix [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) i el projecte fa servir [Versionament Semàntic](https://semver.org/lang/ca/).

## [1.0.0] - sense publicar

Primera versió pública: converteix PDF a EPUB 3 sense connexió a Windows, Linux i Android.

### 📚 Conversió

- Converteix un PDF, diversos o una carpeta (amb o sense subcarpetes) sense fer cap pregunta. L'EPUB es desa al costat del PDF i amb el seu nom (`El meu llibre.pdf` → `El meu llibre.epub`) i, si ja existeix, es deixa, se substitueix o es crea `El meu llibre (2).epub`, segons es triï.
- Llegeix els PDF amb [PDFium](https://pdfium.googlesource.com/pdfium/): text amb la seva mida, negreta i cursiva, imatges, marcadors i metadades.
- **EPUB 3** amb índex navegable aniuat (`nav.xhtml`), `toc.ncx` per a lectors antics, punts de referència, coberta marcada com a tal, *page-list* amb les pàgines de l'original i metadades de títol, autor, idioma i accessibilitat. Els EPUB de les proves passen [EPUBCheck](https://github.com/w3c/epubcheck) 5.4.0 sense errors ni avisos.
- **Maquetació de llibre:** paràgrafs que flueixen també entre pàgines, paraules partides amb guionet unides, capçaleres, peus i números de pàgina fora, cursives i negretes, títols per la mida de la lletra, parts i capítols, índexs impresos amb cada entrada enllaçada, glossaris que no es converteixen en capítols, separadors d'escena i text centrat.
- **Capítols i índex** a partir dels marcadors del PDF (amb tots els seus nivells), dels títols detectats o, si no hi ha ni una cosa ni l'altra, de trams de pàgines. Cada capítol comença en pàgina nova i els grans es parteixen en fitxers d'uns 100 KB.
- **Notes al peu emergents** (o enllaços normals, si es prefereix).
- **Imatges** al seu lloc i amb la seva orientació, en quatre nivells de qualitat; sense elles, un EPUB només de text. Les **taules i els dibuixos vectorials** van com a imatge perquè no es desfacin, amb el seu text com a text alternatiu.
- **Maquetació fixa** (pàgines com a imatge) per a còmics, revistes i mapes, a mà o en automàtic quan el PDF gairebé no té text.
- **Dos estils de text:** clàssic (justificat i amb sagnat) i modern (paràgrafs separats, sense sagnat).
- **Llibres en castellà, català i anglès:** l'idioma es detecta (o es fixa) i decideix les regles de guionets —en català, també la ela geminada— i els textos que l'aplicació afegeix a l'EPUB (Índex, Coberta, Pàgina…), que van en l'idioma del llibre.
- Convertir **no fa servir mai la xarxa**. L'EPUB s'escriu a `<nom>.epub.part` i es reanomena en acabar; el PDF no es modifica. Cancel·la s'atura a l'instant i no deixa fitxers a mitges.
- El mateix PDF dona sempre el mateix contingut i el mateix identificador.

### 🔤 OCR

- Reconeixement de pàgines escanejades sense connexió, amb els models [PP-OCRv6](https://github.com/PaddlePaddle/PaddleOCR) tiny sobre [ONNX Runtime](https://github.com/microsoft/onnxruntime). El motor i els models només es carreguen si hi ha pàgines escanejades.
- El mode automàtic distingeix un llibre escanejat (amb OCR, a text fluid) d'un còmic o un mapa (pàgines com a imatge). En un PDF amb text, les pàgines escanejades soltes passen per l'OCR; les làmines, fotos i dibuixos es queden com a imatge.
- Tres opcions: OCR només a les pàgines sense text, mai o sempre (per a PDF amb el text malmès).
- Arranjaments del que els models no saben llegir: la `¡` d'obertura en castellà i la ela geminada catalana (`l·l`). Reconeix capítols, parts, títols en negreta (pel gruix del traç), paràgrafs i números romans de capítol.
- Diversos motors treballen alhora segons els nuclis de l'equip. A les proves, l'error per caràcter va ser del 0,08 % en un llibre en castellà i del 0,61 % en un de català.
- Si la confiança de l'OCR és baixa, el resum marca el llibre com a «Amb OCR, cal revisar».

### 🖥️ Aplicació de Windows i Linux

- Interfície amb [Slint](https://github.com/slint-ui/slint) amb l'estil de Windows 11 (Fluent), en tema clar o fosc. Pantalles d'Inici, Convertint i Resum.
- Arrossegar i deixar anar, «Tria PDF…» i «Tria carpeta…», cua de fitxers, progrés per fitxer amb la seva fase i total, Cancel·la i resum amb targetes per estat que filtren la llista. Una sola finestra: el que arriba mentre es converteix s'afegeix a la cua.
- Configuració que es desa a l'instant (vegeu *Configuració* al [README](README_ca.md#-configuració)) i que no pregunta mai durant una conversió.
- Interfície en **castellà, català i anglès**, amb dreceres de teclat, lectors de pantalla i ajudes en passar el ratolí. La mida del text segueix la del sistema o es fixa entre el 80 i el 225 %.
- **Menú contextual** i **«Obre amb»**: a Windows, en els PDF i en carpetes, fons de carpeta i unitats (amb «Només aquesta carpeta» i «Amb subcarpetes»), sense permisos d'administrador; a Linux, el llançador del menú d'aplicacions i els menús de [Nautilus](https://gitlab.gnome.org/GNOME/nautilus), [Nemo](https://github.com/linuxmint/nemo) i [Dolphin](https://invent.kde.org/system/dolphin).
- **Mode en segon pla:** icona al costat del rellotge amb el progrés, avís del sistema en acabar i tancament automàtic als 30 segons si no s'obre la finestra.
- L'ordre de terminal **`pdf-epub`** amb les mateixes opcions de conversió, per a scripts i proves (`--simulacion` diu què faria sense escriure res).

### 🤖 Aplicació d'Android

- La mateixa interfície amb l'estil Material, per a Android 9 o posterior (arm64).
- **«Obre amb» i «Comparteix»** amb «pdf->epub», un o diversos PDF. La conversió corre en un servei en primer pla, amb notificació de progrés i «Cancel·la», i la notificació final obre l'EPUB.
- Desa l'EPUB al costat del PDF amb el permís «Accés a tots els fitxers» (l'aplicació el demana, amb una explicació) i, sense ell, a `Download/pdf-epub/`.
- Selectors del sistema per triar PDF i carpetes, mode en segon pla, botó d'apagat, respecte de la zona segura i de la mida de lletra del sistema, i «Obre la carpeta» amb el teu gestor de fitxers.

### 🔄 Actualitzacions

- L'aplicació cerca versions noves en obrir-se, com a molt una vegada al dia (es pot desactivar), i amb «Busca ara». No envia res teu.
- «Actualitza» baixa el fitxer i només l'instal·la si **coincideixen la seva suma SHA-256 i la seva signatura [minisign](https://github.com/jedisct1/minisign)** (amb la clau pública inclosa a l'aplicació) i el comentari signat anomena aquest mateix fitxer. Si no, l'esborra i avisa.
- Cada sistema s'actualitza a la seva manera: l'instal·lador de Windows en silenci, el `.deb` i l'`.rpm` amb el gestor de paquets (demanant la contrasenya amb [polkit](https://github.com/polkit-org/polkit)), l'[AppImage](https://github.com/AppImage/appimagetool) substituint el fitxer i Android amb l'instal·lador del sistema. Si hi ha una conversió en marxa, espera que acabi. Quan s'obre la versió nova, diu «Actualitzada a la versió X».

### 📦 Paquets i publicació

- **Windows:** instal·lador d'[Inno Setup](https://github.com/jrsoftware/issrc) per usuari (sense administrador) en castellà, català i anglès, que s'actualitza a sobre, no deixa baixar de versió sense preguntar i treu el menú contextual en desinstal·lar; i versió portàtil en `.zip`.
- **Linux:** `.deb` i `.rpm` (amb [nfpm](https://github.com/goreleaser/nfpm)), [AppImage](https://github.com/AppImage/appimagetool) sense necessitat de `libfuse2` i `.tar.gz`, compilats a AlmaLinux 9 per valer a qualsevol distribució amb glibc 2.34 o posterior.
- **Android:** APK d'arm64 signat amb la clau de l'aplicació.
- Un flux de GitHub Actions compila i prova cada paquet (Windows Server 2022 i 2025, deu distribucions de Linux i un emulador d'Android 15) abans de publicar.
- Cada Release inclou `SHA256SUMS.txt`, una signatura [minisign](https://github.com/jedisct1/minisign) de cada fitxer, l'atestació de procedència i les instruccions `INSTALAR-<versió>` en castellà, català i anglès.

### 🔒 Seguretat

- Convertir no fa servir la xarxa; el PDF es tracta com a entrada no fiable ([PDFium](https://pdfium.googlesource.com/pdfium/) sense JavaScript ni XFA, text escapat com a XML) i no es modifica mai. Els detalls són a [SECURITY_ca.md](SECURITY_ca.md).
- Les claus de signatura no són al repositori.

### 📖 Documentació

- README, política de seguretat, registre de canvis i notes tècniques, cadascun en castellà, català i anglès.

[1.0.0]: https://github.com/danimagan/pdf-epub/releases/tag/v1.0.0
