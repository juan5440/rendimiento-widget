# Política de seguridad

Este documento explica cómo notificar un problema de seguridad en
**Rendimiento** y qué garantías ofrece el proyecto para que puedas confiar en
el ejecutable que descargas.

## Versiones soportadas

| Versión | ¿Recibe correcciones de seguridad? |
| --- | --- |
| 1.1.x (rama `main`) | Sí |
| 1.0.x | No (se recomienda actualizar a 1.1.x) |
| Anteriores a 1.0 | No |

## Cómo notificar una vulnerabilidad

No publiques el detalle de una vulnerabilidad en un *issue* público. Usa una
de estas dos vías:

1. **GitHub Security Advisories** (preferida): en el repositorio, pestaña
   *Security* → *Report a vulnerability*. La conversación queda privada entre
   tú y el mantenedor.
2. **Correo**: `juansoto1.4.94@gmail.com` con el asunto
   `[Rendimiento] Seguridad`. Si puedes, cifra el mensaje con la clave GPG
   pública que se publique en las notas de la versión.

Incluye, si es posible:

- Versión de Rendimiento y sistema operativo (Windows 10/11 y su compilación, o
  distribución de Linux, escritorio y servidor X11) y arquitectura.
- Pasos para reproducir el problema.
- Impacto que crees que tiene.
- Cualquier prueba de concepto o captura (sin datos personales).

**Compromiso de respuesta** (mejor esfuerzo, proyecto mantenido por una sola
persona): acuse de recibo en 3 días laborables y una primera evaluación en
7 días. Si la vulnerabilidad se confirma, se publicará una versión corregida y
un aviso de seguridad en GitHub; se dará crédito a quien la reporte salvo que
prefiera permanecer en el anonimato. Este proyecto no ofrece recompensas
económicas (*bug bounty*).

## Alcance

Rendimiento es una aplicación **local** para Windows 10/11 de 64 bits y para
Linux `x86_64` con sesión gráfica X11:

- **No tiene código de red**: no abre conexiones, no descarga nada, no envía
  telemetría ni comprueba actualizaciones. Todo lo que muestra se lee de la API
  de Windows o de `/proc` y `/sys` en el propio equipo.
- **No solicita permisos de administrador ni `sudo`** ni instala servicios,
  controladores ni tareas programadas. Todo se ejecuta con los privilegios del
  usuario actual.
- **No usa atajos globales de teclado** (desde la versión 1.1.0 se eliminaron):
  toda la interacción es con el ratón.
- **Dónde escriben**:
  - **Windows, el widget**: `%APPDATA%\RendimientoWidget\config.ini` (posición,
    opacidad y «siempre encima») y, solo si activas *Iniciar con Windows*,
    `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, valor
    `RendimientoWidget`.
  - **Windows, el instalador** (`RendimientoSetup.exe`, tanto el que descargas
    como la copia que deja instalada): `%LOCALAPPDATA%\Programs\Rendimiento\`
    (`Rendimiento.exe` y `RendimientoSetup.exe`), el acceso directo
    `Rendimiento.lnk` en el menú Inicio del usuario y, si marcas la casilla,
    en su escritorio; el valor `RendimientoWidget` de la clave `Run` según la
    casilla *Iniciar con Windows*; y la clave
    `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\RendimientoWidget`
    (valores `DisplayName`, `DisplayVersion`, `Publisher`, `DisplayIcon`,
    `InstallLocation`, `UninstallString`, `QuietUninstallString`, `HelpLink`,
    `URLInfoAbout`, `NoModify`, `NoRepair`, `EstimatedSize`).
  - **Windows, el desinstalador**: se copia a
    `%TEMP%\RendimientoUninstall-<pid>.exe`, borra lo anterior (y
    `%APPDATA%\RendimientoWidget\` solo si se pide) y programa una tarea oculta
    de `cmd.exe` para borrar esa copia temporal.
  - **Linux, el widget**: `$XDG_CONFIG_HOME/rendimiento-widget/config.ini`
    (normalmente `~/.config/rendimiento-widget/config.ini`) y, solo si activas
    *Iniciar con la sesión*, `$XDG_CONFIG_HOME/autostart/rendimiento-widget.desktop`.
    También crea el socket de instancia única
    `$XDG_RUNTIME_DIR/rendimiento-widget-<uid>.sock` (o
    `/tmp/rendimiento-widget-<uid>.sock`), que se borra al salir.
  - **Linux, `install.sh`** (ejecutado por el usuario, sin `sudo`):
    `~/.local/bin/Rendimiento`,
    `~/.local/share/applications/rendimiento-widget.desktop`,
    `~/.local/share/icons/hicolor/scalable/apps/rendimiento-widget.svg` y
    `~/.local/share/doc/rendimiento-widget/LICENSE` (o bajo el `--prefix`
    indicado, respetando `$XDG_DATA_HOME`); con `--autostart`, además, el
    `.desktop` de inicio automático. `uninstall.sh` borra lo anterior y, solo
    con `--purge`, la configuración.
- **Interfaz con el sistema**:
  - **Windows**: ventana por capas, GDI+, PDH (contadores de rendimiento),
    IP Helper (tabla de interfaces), bandeja del sistema y un gancho de ratón
    de bajo nivel (`WH_MOUSE_LL`) que solo actúa con el «clic a través» activo
    para detectar el clic derecho sobre el widget. El instalador usa además
    `IShellLinkW`/`IPersistFile` para los accesos directos y la API de procesos
    (`CreateToolhelp32Snapshot`, `OpenProcess`) únicamente para cerrar un
    `Rendimiento.exe` en marcha antes de actualizar o desinstalar.
  - **Linux**: conexión al servidor X11 local (socket de Xorg), extensión
    SHAPE (para «clic a través») y XEmbed (para el icono de la bandeja). No usa
    red, D-Bus, `systemd` ni `polkit`.

Se consideran vulnerabilidades, entre otros: ejecución de código o escalada de
privilegios a través del ejecutable, carga de una biblioteca desde directorios
no confiables, escritura fuera de las rutas indicadas, bloqueo o interceptación
indebida del ratón más allá de lo descrito, o que el programa envíe
información a la red.

Quedan fuera del alcance los problemas que dependan de un sistema ya
comprometido, de ejecutar el programa como administrador o con `sudo` por
decisión propia, o de modificar manualmente el ejecutable o la configuración.

## Verificar que el ejecutable es auténtico

El código fuente es público y cualquiera puede compilarlo. Además, cada
versión publicada incluye el archivo `SHA256SUMS.txt` con las huellas SHA-256
del widget (`Rendimiento.exe`), del instalador
(`Rendimiento-Setup-1.1.0.exe`) y del paquete Linux
(`Rendimiento-1.1.0-linux-x86_64.tar.gz`).

En Windows (PowerShell):

```powershell
# Compara las huellas de los archivos descargados con las publicadas
Get-Content .\SHA256SUMS.txt
Get-ChildItem .\Rendimiento.exe, .\Rendimiento-Setup-1.1.0.exe |
  ForEach-Object { "$((Get-FileHash $_ -Algorithm SHA256).Hash.ToLower())  $($_.Name)" }
```

En Linux:

```bash
sha256sum -c SHA256SUMS.txt   # para los archivos presentes en la carpeta
sha256sum Rendimiento-1.1.0-linux-x86_64.tar.gz
```

Las cadenas deben coincidir exactamente con las de `SHA256SUMS.txt`. Si no
coinciden, **no ejecutes el archivo** y repórtalo. En el repositorio, el
archivo se encuentra en `dist/SHA256SUMS.txt`. Huellas de la versión 1.1.0:

```text
a896b48886429ed3dd2e93d1fed7eba4c3d3a622a54ce99a9cfdab2b566450c0  Rendimiento.exe
8c09239d75a0f210c14f28652baab65e21f3da45eafc7ab967166fe42b7d969e  Rendimiento-Setup-1.1.0.exe
69495f77936b29f326f1fbbfcc5b862c5284001108ae0abbab1c211f3ac69588  Rendimiento-1.1.0-linux-x86_64.tar.gz
```

El instalador incrusta el widget y lo escribe en
`%LOCALAPPDATA%\Programs\Rendimiento\Rendimiento.exe`; puedes comprobar que la
huella de ese archivo coincide con la de `Rendimiento.exe`. El paquete Linux
incluye el binario estático `Rendimiento`, cuyo SHA-256 también puede
comprobarse tras extraerlo (`sha256sum Rendimiento-1.1.0-linux-x86_64/Rendimiento`).

También puedes comprobarlo tú mismo desde el código fuente:

```powershell
cargo test
cargo test --manifest-path installer\Cargo.toml
powershell -ExecutionPolicy Bypass -File scripts\build.ps1
powershell -ExecutionPolicy Bypass -File scripts\build-linux.ps1
Get-FileHash .\target\release\Rendimiento.exe -Algorithm SHA256
```

La huella de una compilación propia puede variar ligeramente respecto a la
publicada (depende de la versión exacta de Rust, del enlazador y de los
recursos incrustados con rcedit). Lo importante es que el ejecutable que uses
salga de una compilación del código publicado o de una *Release* cuyo
`SHA256SUMS.txt` coincida.

## Prácticas del repositorio

- El repositorio **no contiene secretos**: ni claves privadas, ni tokens, ni
  contraseñas. Las credenciales públicas de confianza (huellas SHA-256, claves
  públicas SSH/GPG y su huella) se publican a propósito en la documentación o
  en las notas de versión; las claves privadas nunca se suben.
- Se recomienda (y se documenta en `docs/PUBLICAR.md`): autenticación en dos
  pasos en GitHub, commits y etiquetas firmadas, rama `main` protegida y
  publicación de *Releases* con los ejecutables, el paquete Linux y su
  `SHA256SUMS.txt`.
- **Windows**: el widget y el instalador no tienen dependencias de terceros en
  `Cargo.toml`; solo enlazan bibliotecas del sistema operativo Windows.
- **Linux**: el crate `linux/` usa crates de terceros fijados en
  `linux/Cargo.lock` (`x11rb`, `tiny-skia`, `ab_glyph`, `libc` y sus
  dependencias transitivas) y se enlaza estáticamente con musl. Las versiones y
  licencias de esos crates pueden revisarse con `cargo tree --manifest-path
  linux/Cargo.toml` y en el archivo de bloqueo.
- La única herramienta externa de compilación es **rcedit v2.0.0**, fijada por
  versión y SHA-256 en `scripts/build.ps1`; se usa para incrustar icono,
  manifiesto y versión en los ejecutables de Windows, no forma parte de ellos.
- Los avisos de seguridad se publican en la pestaña *Security* → *Advisories*
  de GitHub.
