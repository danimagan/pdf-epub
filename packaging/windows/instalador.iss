; Instalador de «Conversor PDF a EPUB» para Windows (Inno Setup 6). Lo compila packaging\windows\empaquetar.ps1:
;   ISCC /DVersion=0.9.0 /DOrigen=dist\obra-windows\pdf-epub /DSalida=dist packaging\windows\instalador.iss
; Instalación por usuario (%LOCALAPPDATA%\Programs\pdf-epub): no pide permisos de administrador.
;
; La app lo usa para actualizarse (crates\app\src\actualizaciones.rs): lo descarga, comprueba su suma y su firma, lo
; lanza con /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /REABRIR=1 /LANG=<es|ca|en> y se cierra. El instalador
; espera a que termine, instala encima y, con /REABRIR=1, la vuelve a abrir.
; Este archivo va en UTF-8 con BOM (por las tildes y la flecha de «pdf→epub»).

#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef Origen
  #define Origen "..\..\dist\obra-windows\pdf-epub"
#endif
#ifndef Salida
  #define Salida "..\..\dist"
#endif
#define Nombre "Conversor PDF a EPUB"
#define Corto "pdf→epub"
#define Exe "pdf-epub-app.exe"
; Lo crea la app al arrancar y dura lo que su proceso (crates\app\src\escritorio.rs).
#define Mutex "pdf-epub-app"
; Donde Windows apunta la versión instalada. Sale de AppId: cambiarlos a la vez (y no cambiar nunca AppId).
#define ClaveDesinstalar "Software\Microsoft\Windows\CurrentVersion\Uninstall\{86C9AB68-133B-4932-B189-5876181DE180}_is1"

[Setup]
; No cambiar nunca AppId: identifica la app para actualizar y desinstalar.
AppId={{86C9AB68-133B-4932-B189-5876181DE180}
AppName={#Nombre}
AppVersion={#Version}
AppVerName={#Nombre} {#Version}
AppPublisher=danimagan
AppPublisherURL=https://github.com/danimagan/pdf-epub
AppSupportURL=https://github.com/danimagan/pdf-epub/issues
AppUpdatesURL=https://github.com/danimagan/pdf-epub/releases
VersionInfoVersion={#Version}
VersionInfoProductName={#Nombre}
DefaultDirName={autopf}\pdf-epub
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#Salida}
OutputBaseFilename=pdf-epub-{#Version}-windows-x64-instalador
SetupIconFile=..\..\ui\icono\pdf-epub.ico
UninstallDisplayIcon={app}\{#Exe}
UninstallDisplayName={#Nombre}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Si la app está abierta, el instalador y el desinstalador piden cerrarla.
AppMutex={#Mutex}
CloseApplications=yes
LicenseFile=..\..\LICENSE
; Idioma: se pregunta en la primera instalación (propone el de Windows) y vale también para la app. Al actualizar
; se usa el de la vez anterior sin preguntar (la app pasa el suyo con /LANG); en la app se cambia en Configuración.
ShowLanguageDialog=yes
UsePreviousLanguage=yes

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "ca"; MessagesFile: "compiler:Languages\Catalan.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Messages]
es.SelectLanguageLabel=Elige el idioma de la instalación y de la app:
ca.SelectLanguageLabel=Tria l'idioma de la instal·lació i de l'aplicació:
en.SelectLanguageLabel=Select the language for the installation and for the app:

[CustomMessages]
es.VersionMasNueva=Ya tienes instalada la versión %1, más nueva que esta (%2).%n%n¿Quieres sustituirla por esta versión anterior? Tu configuración se conserva.
ca.VersionMasNueva=Ja tens instal·lada la versió %1, més nova que aquesta (%2).%n%nVols substituir-la per aquesta versió anterior? La teva configuració es conserva.
en.VersionMasNueva=You already have version %1 installed, which is newer than this one (%2).%n%nDo you want to replace it with this older version? Your settings are kept.

[Tasks]
Name: "escritorio"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Origen}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#Corto}"; Filename: "{app}\{#Exe}"; Comment: "{#Nombre}"
Name: "{autodesktop}\{#Corto}"; Filename: "{app}\{#Exe}"; Comment: "{#Nombre}"; Tasks: escritorio

[Run]
; Menú contextual del Explorador y «Abrir con»: los pone la propia app en el registro del usuario
; (crates\app\src\integracion.rs), salvo que se hayan quitado en Configuración, apuntando a esta instalación. La
; primera vez apunta también el idioma elegido en el instalador.
Filename: "{app}\{#Exe}"; Parameters: "--integrar {language}"; Flags: runasoriginaluser waituntilterminated
Filename: "{app}\{#Exe}"; Description: "{cm:LaunchProgram,{#Corto}}"; Flags: nowait postinstall skipifsilent runasoriginaluser
; Actualización desde la propia app (/REABRIR=1): se vuelve a abrir sola al terminar.
Filename: "{app}\{#Exe}"; Flags: nowait runasoriginaluser; Check: Reabrir

[UninstallRun]
; Quita el menú contextual y «Abrir con». La configuración (%APPDATA%\pdf-epub) se conserva.
Filename: "{app}\{#Exe}"; Parameters: "--quitar-integracion"; Flags: waituntilterminated runhidden; RunOnceId: "QuitarIntegracion"

[Code]
// La app lanza el instalador con /REABRIR=1 y se cierra.
function Reabrir(): Boolean;
begin
  Result := ExpandConstant('{param:REABRIR|0}') = '1';
end;

var
  VersionAnterior: String;   // la que ya está instalada ('' si no hay ninguna)

function LeerVersionAnterior(): String;
begin
  if not RegQueryStringValue(HKCU, '{#ClaveDesinstalar}', 'DisplayVersion', Result) then
    if not RegQueryStringValue(HKLM, '{#ClaveDesinstalar}', 'DisplayVersion', Result) then
      Result := '';
end;

// Quita y devuelve el primer número de una versión «X.Y.Z».
function PrimerNumero(var Version: String): Integer;
var
  P: Integer;
begin
  P := Pos('.', Version);
  if P = 0 then
  begin
    Result := StrToIntDef(Version, 0);
    Version := '';
  end
  else
  begin
    Result := StrToIntDef(Copy(Version, 1, P - 1), 0);
    Version := Copy(Version, P + 1, Length(Version));
  end;
end;

// 1 si A es más nueva que B, -1 si es más antigua y 0 si son la misma.
function CompararVersiones(A, B: String): Integer;
var
  I, X, Y: Integer;
begin
  Result := 0;
  for I := 1 to 3 do
  begin
    X := PrimerNumero(A);
    Y := PrimerNumero(B);
    if X <> Y then
    begin
      if X > Y then Result := 1 else Result := -1;
      Exit;
    end;
  end;
end;

function InitializeSetup(): Boolean;
var
  Espera: Integer;
begin
  Result := True;
  VersionAnterior := LeerVersionAnterior();
  // Al actualizar desde la app, esperar (como mucho 30 s) a que termine de cerrarse antes de tocar sus archivos.
  if Reabrir() then
  begin
    Espera := 0;
    while CheckForMutexes('{#Mutex}') and (Espera < 300) do
    begin
      Sleep(100);
      Espera := Espera + 1;
    end;
  end
  // Instalar una versión más antigua encima de una más nueva: solo si se confirma (en silencio, con
  // /SUPPRESSMSGBOXES, no).
  else if (VersionAnterior <> '') and (CompararVersiones(VersionAnterior, '{#Version}') > 0) then
    Result := SuppressibleMsgBox(FmtMessage(CustomMessage('VersionMasNueva'), [VersionAnterior, '{#Version}']),
                                 mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES;
end;

// Al actualizar (ya hay una versión instalada), la licencia ya se aceptó: no se vuelve a enseñar.
function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = wpLicense) and (VersionAnterior <> '');
end;
