[Castellano](SECURITY.md) · **Català** · [English](SECURITY_en.md)

# 🔒 Política de seguretat

Aquesta política val per a **Conversor PDF a EPUB** (**pdf->epub**): l'aplicació de Windows, Linux i Android, l'ordre `pdf-epub` i els paquets que es publiquen a [Releases](https://github.com/danimagan/pdf-epub/releases).

## 📌 Versions amb suport

| Versió | Suport |
|---|---|
| L'última publicada a Releases (`1.0.x`) | ✅ Es corregeix |
| Les anteriors | ❌ Actualitza abans d'informar |

Només es corregeix l'última versió. L'aplicació t'avisa de les noves i s'actualitza des de *Configuració › Busca ara* (o en obrir-la, una vegada al dia com a molt).

## 📣 Com informar d'una vulnerabilitat

Avisa **en privat**, mai en una *issue* pública:

1. Obre la pestanya **Security** del repositori i prem **Report a vulnerability** ([informe privat de GitHub](https://github.com/danimagan/pdf-epub/security/advisories/new)).
2. Explica què passa, amb quina versió i en quin sistema, i com reproduir-ho.
3. Si cal un PDF per reproduir-ho, descriu-lo o genera'n un de petit amb un script. No adjuntis llibres amb drets d'autor ni documents personals.

> [!WARNING]
> No publiquis els detalls d'una errada de seguretat en una *issue*, un comentari o una discussió abans que estigui corregida.

No hi ha cap correu per a aquest fi: l'informe privat de GitHub és l'únic canal. Quan el problema es corregeixi, es publicarà una versió nova i, si escau, un avís de seguretat a GitHub.

## 🎯 Què entra a l'abast

| Dins | Fora |
|---|---|
| La conversió (`crates/nucleo`), l'ordre `pdf-epub` i l'aplicació (`crates/app`) | Errades de [PDFium](https://pdfium.googlesource.com/pdfium/), [ONNX Runtime](https://github.com/microsoft/onnxruntime), [Slint](https://github.com/slint-ui/slint) i la resta de biblioteques: avisa els seus autors (però explica'ns si afecten aquesta aplicació) |
| L'actualitzador i la comprovació de la suma i la signatura | L'avís de Windows SmartScreen: és esperable (vegeu més avall) |
| Els paquets de cada Release i el flux de GitHub Actions que els compila i els signa | Els lectors d'EPUB que obren el resultat |
| La integració amb el sistema: menú contextual, «Obre amb» i la comunicació entre finestres | PDF que donen un resultat lleig però no fan cap mal: obre una *issue* normal |

## 🧱 Model de seguretat

### Convertir no fa servir la xarxa

El nucli de conversió no té codi de xarxa: les seves úniques dependències són [pdfium-render](https://github.com/ajrcarey/pdfium-render), [image](https://github.com/image-rs/image), [zip](https://github.com/zip-rs/zip2) i, per a l'OCR, [ort](https://github.com/pykeio/ort) en mode `load-dynamic` (sense baixar res: [ONNX Runtime](https://github.com/microsoft/onnxruntime) i els models van dins del paquet). La xarxa només la fa servir l'actualitzador, per cercar versions noves (com a molt una vegada al dia) i baixar-les quan prems «Actualitza». A Android, el permís d'internet existeix només per a això.

### Escriptura segura i PDF intacte

- El PDF s'obre en només lectura i **no es modifica mai**.
- L'EPUB s'escriu primer a `<nom>.epub.part` i, en acabar, es reanomena a `<nom>.epub`. Si la conversió es cancel·la o falla, el `.part` s'esborra: mai no queda un EPUB a mitges.
- La destinació surt sempre de la ruta del PDF (mateix nom, una altra extensió), mai del seu contingut. Si ja existeix un `.epub`, per defecte no es toca (es pot triar substituir-lo o numerar el nou).
- La configuració es desa amb el mateix mètode: fitxer temporal i reanomenament.

### Els PDF són entrada no fiable

Un PDF pot estar manipulat per atacar el programa que l'obre. Per això:

- Es llegeix amb [PDFium](https://pdfium.googlesource.com/pdfium/) (el lector de Chromium) a la compilació de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries) **sense JavaScript ni XFA**; l'aplicació només n'extreu text, imatges, marcadors i metadades, i no executa res del que hi hagi a dins.
- Es comprova la signatura `%PDF-` del fitxer, no només l'extensió.
- Tot el text del PDF que acaba a l'EPUB s'escapa com a XML i se li treuen els caràcters de control que XML no admet.
- La mida de les imatges que es dibuixen està acotada (escala màxima i un costat màxim en píxels).
- Un PDF que demana contrasenya no s'obre ni se li pregunta res.

> [!NOTE]
> [PDFium](https://pdfium.googlesource.com/pdfium/) no s'executa en un procés aïllat (*sandbox*), i l'aplicació no posa cap límit propi al nombre de pàgines ni a la mida del PDF: un PDF enorme o maliciós pot gastar molta memòria o temps. Pots cancel·lar la conversió en qualsevol moment.

### L'actualitzador només instal·la el que és autèntic

L'aplicació cerca l'última versió a l'API de GitHub i, si n'hi ha una de nova, t'ho diu. **No instal·la res sense que premis «Actualitza».** Després:

| Comprovació | Què evita |
|---|---|
| Només accepta fitxers l'adreça dels quals comença per `https://github.com/danimagan/pdf-epub/releases/download/`, amb HTTPS obligatori, noms de fitxer sense rutes i un màxim de 5 redireccions | Baixades d'un altre repositori o escriptura fora de la carpeta de baixades |
| Mides màximes: 4 MB la resposta de GitHub, 64 KB les sumes, 4 KB la signatura i 1 GB el fitxer | Respostes manipulades que omplin la memòria o el disc |
| La **suma SHA-256** del fitxer ha de coincidir amb la de `SHA256SUMS.txt` | Baixades corruptes o canviades |
| La **signatura [minisign](https://github.com/jedisct1/minisign)** del fitxer ha de ser vàlida amb la clau pública inclosa a l'aplicació (es comprova amb [minisign-verify](https://github.com/jedisct1/rust-minisign-verify)) | Una Release manipulada encara que algú canviï també les sumes |
| El comentari signat ha de nomenar aquest mateix fitxer (`file:<nom>`) | Donar per bo un fitxer autèntic d'una altra versió o d'un altre sistema |
| Si alguna cosa falla, s'esborra la baixada i s'avisa en vermell; només es guarda l'última baixada | Deixar fitxers dubtosos al disc |
| Durant una conversió no s'instal·la: s'espera que acabi | Tallar una conversió a mitges |

A més, cada sistema instal·la a la seva manera:

- **Windows (instal·lador):** executa l'instal·lador d'[Inno Setup](https://github.com/jrsoftware/issrc) en mode silenciós, que espera que l'aplicació es tanqui, instal·la a sobre i la torna a obrir. S'instal·la només per al teu usuari, sense permisos d'administrador, i no deixa baixar de versió sense preguntar.
- **Linux (`.deb` i `.rpm`):** instal·la amb el gestor de paquets a través de [polkit](https://github.com/polkit-org/polkit) (`pkexec`), que et demana la contrasenya en una finestra del sistema; l'aplicació no la veu mai.
- **Linux ([AppImage](https://github.com/AppImage/appimagetool)):** copia el fitxer nou al costat del vell i el reanomena a sobre: queda el vell o el nou, mai un a mitges.
- **Android:** obre l'instal·lador del sistema. Android només accepta un APK signat amb la mateixa clau que el que ja hi ha instal·lat.
- La versió portàtil de Windows i el `.tar.gz` de Linux **no s'actualitzen sols**: només t'avisen.

La comprovació de la suma i la signatura no depèn d'HTTPS: encara que algú interceptés la connexió, un fitxer que no estigui signat amb la clau del projecte no s'instal·la.

### Publicació i cadena de subministrament

- Les Releases les genera un flux de GitHub Actions ([`compilar.yml`](.github/workflows/compilar.yml)) quan es puja una etiqueta `vX.Y.Z`. Només es publica si abans passen les proves de cada paquet a Windows Server 2022 i 2025, en deu distribucions de Linux i en un emulador d'Android. Els permisos d'escriptura (`contents`, `id-token`, `attestations`) només els té la feina que publica.
- Cada Release inclou `SHA256SUMS.txt`, una signatura [minisign](https://github.com/jedisct1/minisign) `<fitxer>.minisig` de cada fitxer (comprovada al mateix flux amb la clau pública de l'aplicació) i, amb el repositori públic, una **atestació de procedència** de cada fitxer amb [actions/attest-build-provenance](https://github.com/actions/attest-build-provenance), que es comprova amb la [CLI de GitHub](https://github.com/cli/cli) (vegeu *Comprovar la baixada* al [README](README_ca.md#-comprovar-la-baixada)).
- Tot el que és extern i s'hi inclou va amb una **versió i una suma SHA-256 fixades** als scripts, i es rebutja si no coincideixen: [PDFium](https://pdfium.googlesource.com/pdfium/) (compilat per [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries), l'atestació del qual s'ha verificat), [ONNX Runtime](https://github.com/microsoft/onnxruntime) (el paquet oficial de Microsoft, no el d'altres distribuïdors), els models de [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR), [nfpm](https://github.com/goreleaser/nfpm), l'arrencada d'[AppImage](https://github.com/AppImage/appimagetool) i [EPUBCheck](https://github.com/w3c/epubcheck).
- `Cargo.lock` és al repositori i el flux compila amb `--locked`. [ort](https://github.com/pykeio/ort) està fixat a un *commit* revisat. Les dependències noves es revisen abans d'afegir-les: el seu codi de compilació, les seves baixades i el seu accés a credencials, sense executar-les.
- La integració amb el sistema (registre de Windows, scripts i menús dels gestors de fitxers de Linux) s'escriu només a la part del teu usuari; es treu en desinstal·lar i, el menú contextual, també en desactivar l'opció.
- Perquè hi hagi una sola finestra, les instàncies de l'aplicació es parlen per `127.0.0.1` amb una clau aleatòria que només llegeix el teu usuari; un missatge sense aquesta clau s'ignora.

### Les claus

| Clau | Per a què | On és |
|---|---|---|
| Clau secreta de [minisign](https://github.com/jedisct1/minisign) (Ed25519, amb contrasenya) | Signar cada fitxer de les Releases | En un *secret* de GitHub Actions i en una còpia de l'autor fora del repositori |
| Clau pública de [minisign](https://github.com/jedisct1/minisign) | Comprovar les signatures | Dins de l'aplicació i al README |
| Magatzem de claus de l'APK | Signar l'APK d'Android | En un *secret* de GitHub Actions i en una còpia de l'autor fora del repositori |

**Cap clau secreta és al repositori** (`*.key` i `*.keystore` són a `.gitignore`). El flux escriu la clau en un fitxer que només llegeix el seu usuari i l'esborra en acabar. Com que la clau pública va dins de l'aplicació, canviar de clau exigiria instal·lar a mà una versió nova; i sense la clau de l'APK, els mòbils no acceptarien actualitzacions.

### El que no cobreix

- **L'instal·lador de Windows no porta signatura de codi** d'una autoritat comercial: Windows SmartScreen avisa que «no és d'ús comú». Comprova la suma i la signatura abans d'obrir-lo.
- **Els `.rpm` no porten signatura de `rpm`**: la seva autenticitat la donen la suma, la signatura [minisign](https://github.com/jedisct1/minisign) i l'atestació. Per això a openSUSE cal instal·lar amb `--allow-unsigned-rpm`.
- **A Android** cal permetre «Instal·la aplicacions desconegudes» i, per desar l'EPUB al costat del PDF, «Accés a tots els fitxers». L'aplicació fa servir aquest permís només per llegir els PDF que li dones i escriure els EPUB; sense ell, escriu a `Download/pdf-epub/`.

Gràcies per ajudar a fer l'aplicació més segura.
