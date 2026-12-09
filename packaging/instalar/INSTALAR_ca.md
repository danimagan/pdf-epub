[Castellano](INSTALAR-{VERSION}.md) · **Català** · [English](INSTALAR-{VERSION}_en.md)

# 📥 Instal·lar Conversor PDF a EPUB {VERSION}

«Conversor PDF a EPUB» (**pdf->epub**) converteix PDF a EPUB sense connexió. Aquesta guia t'explica quin fitxer d'aquesta versió has de baixar, com instal·lar-lo i com comprovar que és l'autèntic.

> [!NOTE]
> La conversió no fa servir mai internet. La xarxa només s'usa per cercar actualitzacions (com a molt una vegada al dia).

## 🧭 Quin fitxer necessito?

| Sistema | Fitxer | S'actualitza sol des de l'aplicació |
|---|---|---|
| Windows 10/11 (x64), el més còmode | `pdf-epub-{VERSION}-windows-x64-instalador.exe` | ✅ |
| Windows 10/11 (x64), sense instal·lar | `pdf-epub-{VERSION}-windows-x64-portable.zip` | ❌ (t'avisa que hi ha una versió nova) |
| Ubuntu 22.04+, Debian 12+, Linux Mint… | `pdf-epub_{VERSION}_amd64.deb` | ✅ |
| Fedora, AlmaLinux/Rocky/RHEL 9+, openSUSE | `pdf-epub-{VERSION}-1.x86_64.rpm` | ✅ |
| Qualsevol Linux amb glibc 2.34+ | `pdf-epub-{VERSION}-x86_64.AppImage` | ✅ (substitueix el fitxer) |
| Linux, sense instal·lar | `pdf-epub-{VERSION}-linux-x86_64.tar.gz` | ❌ |
| Android 9+ (arm64) | `pdf-epub-{VERSION}-android-arm64.apk` | ✅ |

## 🪟 Windows

### Instal·lador

1. Baixa `pdf-epub-{VERSION}-windows-x64-instalador.exe` i [comprova'l](#-comprovar-que-la-baixada-és-autèntica).
2. Obre'l. S'instal·la només per al teu usuari, **sense permisos d'administrador**, a `%LOCALAPPDATA%\Programs\pdf-epub`.
3. Tria l'idioma (castellano, català o English): és també l'idioma de l'aplicació.

Crea l'accés directe «pdf→epub» al menú Inici (el de l'escriptori és opcional) i afegeix «pdf->epub» al menú contextual de l'Explorador (PDF i carpetes, amb «Només aquesta carpeta» i «Amb subcarpetes»; a Windows 11, dins de «Mostra més opcions») i a «Obre amb». També deixa l'eina de línia d'ordres `pdf-epub.exe` a la carpeta d'instal·lació.

> [!WARNING]
> Windows SmartScreen pot avisar que l'instal·lador «no és d'ús comú», perquè no està signat amb un certificat comercial. Comprova abans la baixada amb la suma i la signatura (més avall). Si coincideixen, prem «Més informació › Executa igualment».

**Desinstal·lar:** Configuració › Aplicacions › «Conversor PDF a EPUB» › Desinstal·la. Treu el menú contextual i «Obre amb». La teva configuració es conserva a `%APPDATA%\pdf-epub`; esborra aquesta carpeta si també vols eliminar-la.

### Portàtil

Descomprimeix `pdf-epub-{VERSION}-windows-x64-portable.zip` on vulguis i obre `pdf-epub-app.exe`. El menú contextual ve desactivat (pots activar-lo a Configuració). No s'actualitza sol: l'aplicació t'avisa quan hi ha una versió nova.

**Treure'l:** a Configuració desactiva el menú contextual i esborra la carpeta.

## 🐧 Linux

L'eina de línia d'ordres `pdf-epub` també s'instal·la amb el `.deb` i l'`.rpm` (queda al `PATH`).

### Ubuntu, Debian, Linux Mint… (.deb)

```bash
sudo apt install ./pdf-epub_{VERSION}_amd64.deb
```

Desinstal·lar: `sudo apt remove pdf-epub`. Per actualitzar des de l'aplicació, et demana la contrasenya del sistema.

### Fedora, AlmaLinux, Rocky, RHEL, openSUSE (.rpm)

```bash
# Fedora, AlmaLinux, Rocky, RHEL
sudo dnf install ./pdf-epub-{VERSION}-1.x86_64.rpm

# openSUSE
sudo zypper install --allow-unsigned-rpm ./pdf-epub-{VERSION}-1.x86_64.rpm
```

Desinstal·lar: `sudo dnf remove pdf-epub` o `sudo zypper remove pdf-epub`. S'actualitza des de l'aplicació.

### AppImage

Serveix en qualsevol distribució amb glibc 2.34 o posterior i no necessita `libfuse2`. El format és [AppImage](https://github.com/AppImage/appimagetool).

```bash
chmod +x pdf-epub-{VERSION}-x86_64.AppImage
./pdf-epub-{VERSION}-x86_64.AppImage
```

L'eina de línia d'ordres va dins del mateix fitxer:

```bash
./pdf-epub-{VERSION}-x86_64.AppImage pdf-epub llibre.pdf
```

S'actualitza sol substituint el fitxer. El menú contextual ve desactivat. **Treure'l:** si l'has activat, desactiva'l abans a Configuració i esborra el fitxer.

### Comprimit (.tar.gz)

Descomprimeix `pdf-epub-{VERSION}-linux-x86_64.tar.gz` i executa `pdf-epub/pdf-epub-app`. No s'actualitza sol.

## 🤖 Android

1. Baixa `pdf-epub-{VERSION}-android-arm64.apk` (Android 9 o posterior, arm64) i [comprova'l](#-comprovar-que-la-baixada-és-autèntica) si vols.
2. Obre'l. Android et demanarà permetre «Instal·la aplicacions desconegudes» al teu navegador o gestor de fitxers.
3. La primera vegada, l'aplicació demana «Accés a tots els fitxers» per desar cada EPUB al costat del seu PDF. Sense aquest permís, els EPUB van a `Download/pdf-epub/`.

S'actualitza des de l'aplicació (s'obre l'instal·lador d'Android). Es desinstal·la com qualsevol altra aplicació.

## 🔒 Comprovar que la baixada és autèntica

Cada fitxer de la Release es pot comprovar de tres maneres, de menys a més garantia. Millor fer-ne servir més d'una.

| Mètode | Què demostra |
|---|---|
| Suma SHA-256 | Que el fitxer no s'ha corromput ni canviat durant la baixada |
| Signatura minisign | Que el va signar la clau del projecte (no es pot falsificar encara que algú manipuli la Release) |
| Atestació de procedència | Que el va compilar el flux de GitHub Actions d'aquest repositori |

> [!IMPORTANT]
> L'aplicació mateixa comprova la suma i la signatura minisign abans d'instal·lar una actualització. Si no coincideixen, no instal·la res.

### 1. Suma SHA-256

La Release inclou `SHA256SUMS.txt`. Baixa'l juntament amb el fitxer.

```powershell
# Windows (PowerShell): compara el resultat amb la línia del fitxer a SHA256SUMS.txt
Get-FileHash .\pdf-epub-{VERSION}-windows-x64-instalador.exe -Algorithm SHA256
```

```bash
# Linux: comprova els fitxers que hagis baixat
sha256sum -c SHA256SUMS.txt --ignore-missing
```

### 2. Signatura minisign

Cada fitxer té el seu `<fitxer>.minisig`. Amb [minisign](https://github.com/jedisct1/minisign) i la clau pública del projecte:

```bash
minisign -Vm <fitxer> -P RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk
```

Clau pública: `RWTIG4cjyItNW6owK+28HE85a0Ej4ZCd+cjgwFufW9L8RUECMRi9ItGk`

### 3. Atestació de procedència

Amb la [CLI de GitHub](https://github.com/cli/cli) (`gh`):

```bash
gh attestation verify <fitxer> -R danimagan/pdf-epub
```

Demostra que el fitxer el va compilar el flux de GitHub Actions d'aquest repositori.

### Certificat de signatura de l'APK (per a usuaris avançats)

L'APK està signat amb la clau de l'aplicació. Pots veure'n l'empremta amb `apksigner verify --print-certs` (d'[apksigner](https://android.googlesource.com/platform/tools/apksig), inclòs a les build-tools de l'SDK d'Android). L'empremta SHA-256 del certificat ha de ser:

```text
58:13:33:21:8E:A0:86:78:11:EB:9E:93:C7:CA:6B:DF:3F:74:C6:60:7F:8F:C9:F1:15:3D:B0:37:7E:38:BA:55
```
