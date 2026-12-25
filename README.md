# Rendimiento · widget para Windows 11

<img src="docs/icon.png" width="96" align="right" alt="Icono de Rendimiento">

[![Última versión](https://img.shields.io/github/v/release/juan5440/rendimiento-widget?style=flat-square&label=versi%C3%B3n&color=0ea5e9)](https://github.com/juan5440/rendimiento-widget/releases/latest)
[![Descargas](https://img.shields.io/github/downloads/juan5440/rendimiento-widget/total?style=flat-square&label=descargas&color=22c55e)](https://github.com/juan5440/rendimiento-widget/releases)
[![Licencia MIT](https://img.shields.io/badge/licencia-MIT-3b82f6?style=flat-square)](LICENSE)
[![Windows 11 x64](https://img.shields.io/badge/Windows%2011-x64-0078D4?style=flat-square&logo=windows11&logoColor=white)](#requisitos)
[![Rust 1.96](https://img.shields.io/badge/Rust-1.96-DEA584?style=flat-square&logo=rust&logoColor=white)](#tecnologías-y-herramientas)

Widget de escritorio **transparente y ligero** que muestra el rendimiento de tu
laptop en tiempo real: **CPU, memoria RAM, GPU, red y batería**.

Escrito en **Rust puro**, sin dependencias externas y sin frameworks gráficos
pesados: usa directamente la API de Windows (ventana por capas + GDI+) y
duerme entre muestras.

![vista](docs/preview.png)

## Requisitos

- Windows 10 u 11 de 64 bits (`x64`); probado en Windows 11 25H2.
- Usuario normal: **no** pide permisos de administrador.
- Sin dependencias externas ni redistribuibles: solo bibliotecas del sistema.
- ~1,2 MB en disco si usas el instalador (el widget portátil ocupa ~385 KB).

## Descargar

[![Descargar instalador](https://img.shields.io/badge/Descargar_instalador-Rendimiento_1.0.0-0ea5e9?style=for-the-badge&logo=windows11&logoColor=white)](https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento-Setup-1.0.0.exe)
[![Descargar portable](https://img.shields.io/badge/Descargar_portable-Rendimiento.exe-334155?style=for-the-badge&logo=github&logoColor=white)](https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento.exe)
[![Todas las versiones](https://img.shields.io/badge/Releases-Todas_las_versiones-22c55e?style=for-the-badge&logo=github&logoColor=white)](https://github.com/juan5440/rendimiento-widget/releases)

| Archivo | Qué es | Tamaño |
| --- | --- | --- |
| `Rendimiento-Setup-1.0.0.exe` | **Instalador recomendado** (un solo archivo, sin administrador) | ~732 KB |
| `Rendimiento.exe` | Versión portátil (no instala nada) | ~385 KB |
| `SHA256SUMS.txt` | Huellas SHA-256 de los dos ejecutables | 176 bytes |

Los enlaces llevan a la última *Release* publicada en
[github.com/juan5440/rendimiento-widget/releases](https://github.com/juan5440/rendimiento-widget/releases).
El instalador:

- se instala **solo para tu usuario** en `%LOCALAPPDATA%\Programs\Rendimiento`,
  sin pedir permisos de administrador ni tocar `Program Files`;
- crea el acceso directo del menú Inicio y (opcional) el del escritorio, ambos
  con el **icono propio de la aplicación**;
- lo registra en **Configuración → Aplicaciones → Aplicaciones instaladas**,
  con su icono, versión, tamaño estimado y desinstalador;
- activa el **inicio con Windows** y abre el widget al terminar (puedes
  desmarcar cualquiera de las dos casillas);
- se puede actualizar ejecutando el instalador nuevo: cierra el widget en
  marcha, conserva tu configuración y lo vuelve a abrir.

> **Aviso de SmartScreen.** Ni el instalador ni el widget están firmados con un
> certificado de código (son de pago), así que Windows puede mostrar «Windows ha
> protegido su PC» la primera vez. Pulsa *Más información* → *Ejecutar de todas
> formas* solo después de comprobar el SHA-256 (ver
> [Verificar la descarga](#verificar-la-descarga-y-confiar-en-el-ejecutable)) y
> leer la [guía de instalación](docs/INSTALACION.md).

Instalación desatendida y opciones (`--silent`, `--no-autostart`,
`--no-desktop`, `--no-run`, `--uninstall`, `--purge-config`):
[Guía de instalación](docs/INSTALACION.md).

[**Guía de instalación completa →**](docs/INSTALACION.md)

## Tecnologías y herramientas

<table>
  <tr>
    <td align="center" width="124"><img src="docs/icons/rust.svg" width="56" alt="Rust"><br><b>Rust</b><br><sub>Lenguaje y Cargo</sub></td>
    <td align="center" width="124"><img src="docs/icons/windows11.svg" width="56" alt="Windows 11"><br><b>Windows 11</b><br><sub>Sistema objetivo x64</sub></td>
    <td align="center" width="124"><img src="docs/icons/win32.svg" width="56" alt="Win32 API"><br><b>Win32 API</b><br><sub>Ventana, bandeja, menú, atajos</sub></td>
    <td align="center" width="124"><img src="docs/icons/gdiplus.svg" width="56" alt="GDI+"><br><b>GDI+</b><br><sub>Dibujo vectorial con antialias</sub></td>
    <td align="center" width="124"><img src="docs/icons/pdh.svg" width="56" alt="PDH"><br><b>PDH</b><br><sub>Contadores de rendimiento (GPU)</sub></td>
    <td align="center" width="124"><img src="docs/icons/iphlpapi.svg" width="56" alt="IP Helper"><br><b>IP Helper</b><br><sub>Tráfico de red</sub></td>
  </tr>
  <tr>
    <td align="center" width="124"><img src="docs/icons/powershell.svg" width="56" alt="PowerShell"><br><b>PowerShell</b><br><sub>Scripts de icono y compilación</sub></td>
    <td align="center" width="124"><img src="docs/icons/git.svg" width="56" alt="Git"><br><b>Git</b><br><sub>Control de versiones</sub></td>
    <td align="center" width="124"><img src="docs/icons/github.svg" width="56" alt="GitHub"><br><b>GitHub</b><br><sub>Código, Releases y guías</sub></td>
    <td align="center" width="124"><img src="docs/icons/rcedit.svg" width="56" alt="rcedit"><br><b>rcedit</b><br><sub>Icono, manifiesto y versión en los .exe</sub></td>
    <td align="center" width="124"><img src="docs/icons/markdown.svg" width="56" alt="Markdown"><br><b>Markdown</b><br><sub>Documentación y guías</sub></td>
    <td align="center" width="124"><img src="docs/icon.png" width="56" alt="Icono de la aplicación"><br><b>Icono propio</b><br><sub>Widget, bandeja, accesos e instalador</sub></td>
  </tr>
</table>

- **Rust + Cargo** (toolchain `x86_64-pc-windows-gnu` 1.96.0, sin crates de
  terceros): widget e instalador.
- **Win32 API**: `WS_EX_LAYERED` + `UpdateLayeredWindow`, bandeja
  (`Shell_NotifyIconW`), menús, atajos globales, gancho `WH_MOUSE_LL` e
  instalación por usuario (Registro `HKCU`, `IShellLinkW`).
- **GDI+** y **PDH**: se cargan dinámicamente con `LoadLibraryW`; **IP Helper**
  (`iphlpapi`) se enlaza para `GetIfTable2`.
- **rcedit v2.0.0** (fijado por versión y SHA-256 en `scripts/build.ps1`):
  incrusta `assets/rendimiento.ico`, `assets/app.manifest` y la información de
  versión en `Rendimiento.exe` y `RendimientoSetup.exe`.
- Iconos de tecnologías en `docs/icons/`: los de Rust, Windows 11, PowerShell,
  Git, GitHub y Markdown proceden de
  [Simple Icons](https://simpleicons.org/) y
  [Devicon](https://devicon.dev/); los de Win32, GDI+, PDH, IP Helper, rcedit y
  los indicadores son propios. Detalles y licencias en
  [docs/icons/LEEME.md](docs/icons/LEEME.md). Son marcas de sus respectivos
  proyectos y se usan solo para identificarlos.

## Documentación

- **[Guía de usuario](docs/USUARIO.md)**: qué muestra, cómo moverlo, opacidad,
  menú contextual, modo «clic a través», configuración y solución de problemas.
- **[Guía de instalación](docs/INSTALACION.md)**: instalar con el instalador o
  en modo portátil, verificar la descarga, opciones de línea de comandos,
  actualizar, desinstalar y compilar desde el código fuente.
- **[Publicar en GitHub](docs/PUBLICAR.md)**: cómo obtener y aplicar una
  licencia libre, subir el repositorio, publicar versiones verificables y qué
  credenciales públicas dan confianza (sin subir nunca secretos).
- **[Política de seguridad](SECURITY.md)**: cómo notificar una vulnerabilidad y
  alcance del programa.

## Características

- **Transparencia real por píxel** (`WS_EX_LAYERED` + `UpdateLayeredWindow`):
  tarjeta de cristal oscuro con esquinas redondeadas, sombra suave y halos de
  color muy tenues. No es un rectángulo opaco.
- **Aspecto cuidado**: anillo de CPU con degradado de color según la carga
  (cian → ámbar → rojo), barras de Memoria y GPU, tráfico de red y estado de
  la batería (se oculta sola en equipos sin batería).
- **Icono propio**: un indicador con anillo degradado y aguja que aparece en el
  ejecutable, en la ventana, en la bandeja del sistema, en los accesos directos,
  en *Aplicaciones instaladas* y en el instalador.
- **Consumo mínimo**:
  - 1 muestra por segundo (temporizador del sistema, sin bucle ocupado).
  - La capa estática (tarjeta, sombra, títulos, etiquetas, pistas) se dibuja
    una sola vez y se reutiliza con un `memcpy`; solo se repinta encima lo
    que cambia. Las medidas de cada texto se memorizan por fuente.
  - Solo se redibuja cuando algún dígito visible cambia, y la animación
    (~0,25 s, 6 fotogramas) usa un temporizador extra que **se apaga al
    terminar**.
  - Sin GPU: todo se pinta en CPU sobre un único mapa de bits de ~380 KB.
  - Un solo hilo de interfaz, sin DirectX, sin WebView, sin frameworks.
- **Interacción**:
  - Arrastra con el botón izquierdo para moverlo.
  - Rueda del ratón sobre el widget: opacidad ±5 % (con **Mayús**, ±1 %),
    de 35 % a 100 %. En el menú contextual se ve la opacidad actual, hay
    botones *Más opaco* / *Más transparente* (±5 %) y un submenú *Ajuste fino
    y valores* con pasos de ±1 % y valores predefinidos de 35 % a 100 %.
  - **Clic derecho: menú contextual, siempre**, incluso con el modo «clic a
    través» activo (en ese caso el clic derecho además recupera el widget y
    lo deja editable; solo los clics izquierdos atraviesan la ventana).
  - **Icono en la bandeja del sistema** (junto al reloj; en Windows 11 puede
    estar dentro de la flecha `^`). **Doble clic** en él quita el modo «clic a
    través» y trae el widget al frente; **clic derecho** abre el mismo menú
    contextual. Es otra vía de recuperación que no depende de ningún atajo.
  - `Ctrl + Alt + L`: activa/desactiva «clic a través» (el ratón atraviesa
    el widget). Si otro programa ya usa ese atajo, se usa automáticamente
    `Ctrl + Alt + Mayús + L` (el menú indica cuál está activo). Volver a abrir
    `Rendimiento.exe` con el widget ya en marcha también quita el modo «clic a
    través» y lo trae al frente.
- **Instalador por usuario**: un solo `.exe` (sin administrador) que instala,
  crea accesos directos, registra la aplicación en *Aplicaciones instaladas* y
  desinstala limpiamente; admite instalación desatendida.
- **Recuerda**: guarda posición, opacidad y «siempre encima» en
  `%APPDATA%\RendimientoWidget\config.ini`.
- **Inicio con Windows** opcional desde el instalador o el menú (clave `Run`
  del usuario, sin permisos de administrador).
- **Escalado por DPI**: nítido al 100 %, 125 %, 150 %… y se adapta si mueves
  el widget a otro monitor. El instalador también es *per-monitor DPI aware*.
- **Multi-monitor**: recuerda la posición y se recoloca si un monitor
  desaparece.

## Uso

### Instalar (recomendado)

1. Descarga `Rendimiento-Setup-1.0.0.exe` de la sección [Descargar](#descargar)
   y comprueba su SHA-256 (ver más abajo).
2. Ejecútalo con doble clic. No pide administrador.
3. Deja marcadas las opciones que quieras (*Iniciar con Windows*, acceso
   directo en el escritorio, abrir al terminar) y pulsa **Instalar**.
4. Para desinstalar: **Configuración → Aplicaciones → Aplicaciones instaladas →
   Rendimiento → Desinstalar**, o ejecuta `RendimientoSetup.exe --uninstall`.
   Te preguntará si quieres conservar la configuración.

### Ejecutar sin instalar (portátil)

Descarga `Rendimiento.exe` y ábrelo con doble clic. No escribe en el Registro
salvo que actives *Iniciar con Windows* desde el menú contextual.

### Compilar desde el código fuente

```powershell
# 1) (Opcional) regenerar el icono assets\rendimiento.ico y docs\icon.png
powershell -ExecutionPolicy Bypass -File scripts\make-icon.ps1

# 2) Compilar widget + instalador, incrustar icono/manifiesto/versión,
#    actualizar dist\ y regenerar dist\SHA256SUMS.txt
powershell -ExecutionPolicy Bypass -File scripts\build.ps1

# 3) Pruebas de layout de las estructuras Win32 copiadas a mano
cargo test
cargo test --manifest-path installer\Cargo.toml
```

`scripts\build.ps1` usa por defecto el toolchain portátil
`%LOCALAPPDATA%\RustToolchain\toolchain` (se puede cambiar con `-Toolchain` y
`-CargoHome`), descarga **rcedit v2.0.0** en `tools\` comprobando su SHA-256 y
deja en `dist\`:

- `Rendimiento.exe` (widget con icono, manifiesto y versión),
- `Rendimiento-Setup-1.0.0.exe` (instalador con el widget incrustado),
- `SHA256SUMS.txt` (huellas de los dos archivos anteriores).

El script cierra antes cualquier instancia de `Rendimiento.exe` que se ejecute
desde este repositorio (si no, el enlazador no puede reemplazar el ejecutable).

Si solo quieres el widget sin icono incrustado:

```powershell
cargo build --release
# queda en target\release\Rendimiento.exe
```

Requisitos para compilar:

- Rust estable instalado con [rustup](https://rustup.rs) (o un toolchain
  portátil). Sirve tanto `x86_64-pc-windows-msvc` (el de por defecto en
  Windows) como `x86_64-pc-windows-gnu`, que no necesita Visual Studio Build
  Tools. Este proyecto se compiló con el toolchain GNU de Rust 1.96.0.
- No hay dependencias de terceros: no hace falta descargar ningún crate.
- No hace falta ningún SDK ni librería de importación extra: `gdiplus.dll` y
  `pdh.dll` se cargan en tiempo de ejecución.

### Menú contextual (clic derecho)

| Opción | Descripción |
| --- | --- |
| Siempre encima | Mantiene el widget por delante del resto de ventanas. |
| Permitir / Quitar «clic a través» | El ratón ignora el widget (solo el clic izquierdo; el clic derecho sigue abriendo este menú). Para recuperarlo: clic derecho sobre el widget, icono de la bandeja (doble clic o clic derecho), `Ctrl + Alt + L` / `Ctrl + Alt + Mayús + L`, o volver a abrir `Rendimiento.exe`. |
| Iniciar con Windows | Registra/desregistra el inicio automático. |
| Opacidad actual / Más opaco / Más transparente | Muestra la opacidad actual y la ajusta en pasos de ±5 % (como la rueda del ratón). |
| Ajuste fino y valores | Submenú con pasos de ±1 % (como Mayús + rueda) y valores predefinidos del 35 % al 100 %; el valor actual aparece marcado con ✓. |
| Restablecer posición | Lo devuelve a la esquina superior derecha. |
| Salir | Cierra el widget guardando la configuración. |

## Qué muestra

| Indicador | Origen en Windows | Notas |
| --- | --- | --- |
| <img src="docs/icons/cpu.svg" width="22" alt="CPU"> **CPU** | `GetSystemTimes` | Porcentaje global de uso; el anillo cambia de color con la carga. |
| <img src="docs/icons/ram.svg" width="22" alt="Memoria"> **Memoria** | `GlobalMemoryStatusEx` | Porcentaje y «usado de total» en GB. |
| <img src="docs/icons/gpu.svg" width="22" alt="GPU"> **GPU** | Contador PDH `\GPU Engine(*)\Utilization Percentage` | Se agrupa por motor y se toma el más cargado, como el Administrador de tareas. Si el equipo no expone el contador, la fila se oculta. |
| <img src="docs/icons/red.svg" width="22" alt="Red"> **Red** | `GetIfTable2` | Velocidad de subida (`↑`) y bajada (`↓`) en B/s, KB/s o MB/s. |
| <img src="docs/icons/bateria.svg" width="22" alt="Batería"> **Batería** | `GetSystemPowerStatus` | Porcentaje; en verde mientras carga, en rojo si queda ≤ 20 %. |

## Consumo medido

En la laptop de prueba (Intel Core i7-10510U, 8 hilos, Windows 11):

| Métrica | Valor medido |
| --- | --- |
| Memoria en reposo (working set) | ~19–23 MB (≈ 8 MB privados; el resto es la DLL de GDI+ compartida) |
| CPU en reposo | ~10–20 ms por segundo (≈ 0,1–0,2 % de un núcleo; menos del 0,03 % del total en 8 hilos) |
| Picos al arrancar | ~1 s de CPU la primera vez (inicializa PDH y GDI+) |
| Tamaño del widget | 385 KB (394 240 bytes, con icono y manifiesto) |
| Tamaño del instalador | 732 KB (749 056 bytes, con el widget incrustado) |
| Frecuencia de muestreo | 1 Hz + animación de 0,25 s (6 fotogramas) solo cuando cambia algo visible |

> Medido en la laptop de prueba (Intel Core i7-10510U, 8 hilos, Windows 11
> 25H2, pantalla al 125 %). Puedes comprobarlo con
> `Get-Process Rendimiento | Select-Object WorkingSet64, PrivateMemorySize64, CPU`.

## Configuración

`%APPDATA%\RendimientoWidget\config.ini`:

```ini
x=1487
y=18
opacity=0.800
topmost=1
```

La opacidad va de 0,35 a 1,00 (35 % – 100 %) y se ajusta con la rueda del ratón
(±5 %, o ±1 % con Mayús) o desde el menú contextual (botones ±5 %, pasos finos
de ±1 % y valores predefinidos).
Borra el archivo para volver a los valores por defecto. El instalador y el
desinstalador conservan este archivo salvo que pidas borrarlo
(`--purge-config` o respondiendo *No* en la confirmación del desinstalador).

## Estructura del proyecto

```
rendimiento-widget/
├─ Cargo.toml
├─ LICENSE                    Licencia MIT
├─ README.md
├─ SECURITY.md                Política de seguridad
├─ src/                       Widget (crate principal, sin dependencias)
│  ├─ main.rs        Ventana por capas, bucle de mensajes, animación, menú, bandeja e icono
│  ├─ metrics.rs     CPU, RAM, GPU (PDH), red y batería
│  ├─ render.rs      Dibujo vectorial con GDI+ sobre DIB premultiplicado
│  ├─ gdiplus.rs     Declaraciones de la API plana de GDI+
│  ├─ ffi.rs         Declaraciones mínimas de Win32 / PDH / IP Helper / Registro
│  ├─ config.rs      Configuración persistente
│  └─ autostart.rs   Inicio automático con Windows
├─ installer/                 Instalador y desinstalador (crate independiente)
│  ├─ Cargo.toml
│  └─ src/
│     ├─ main.rs     Interfaz, instalación, desinstalación y desinstalación diferida
│     └─ ffi.rs      Declaraciones mínimas de Win32 / COM / Registro
├─ assets/
│  ├─ rendimiento.ico        Icono multi-resolución (16–256 px)
│  └─ app.manifest           DPI PerMonitorV2, Common Controls v6, asInvoker
├─ scripts/
│  ├─ make-icon.ps1          Genera el icono con System.Drawing
│  └─ build.ps1              Compila, aplica rcedit y actualiza dist\
├─ docs/
│  ├─ icon.png               Vista previa del icono
│  ├─ preview.png            Captura de ejemplo
│  ├─ icons/                 Iconos SVG de tecnologías, herramientas e indicadores
│  ├─ USUARIO.md             Guía de usuario
│  ├─ INSTALACION.md         Guía de instalación y compilación
│  └─ PUBLICAR.md            Cómo publicar en GitHub, licencias y credenciales
└─ dist/
   ├─ Rendimiento.exe                  Widget listo para usar
   ├─ Rendimiento-Setup-1.0.0.exe      Instalador
   └─ SHA256SUMS.txt                   Huellas SHA-256 de ambos ejecutables
```

## Cómo funciona (resumen técnico)

1. Se crea una ventana `WS_POPUP` con `WS_EX_LAYERED | WS_EX_TOOLWINDOW |
   WS_EX_NOACTIVATE` (no aparece en la barra de tareas ni roba el foco).
2. La capa estática se pinta una vez en un DIB de 32 bits con alfa
   premultiplicado usando GDI+ en modo *antialias* (formas, degradados,
   sombra por capas y texto) y se guarda en memoria. Cada fotograma empieza
   copiándola y dibuja encima solo el arco de CPU, los rellenos de las
   barras, la batería y las cifras; se presenta con `UpdateLayeredWindow`,
   lo que da transparencia real por píxel.
3. Un temporizador de 1 segundo toma la muestra; si algún valor visible
   cambia, se lanza una animación *ease-out* de 0,25 s con un temporizador de
   45 ms que se destruye al acabar. Si lo único que cambia son las cifras de
   red, se repinta una sola vez sin animación. Si nada visible cambia, no se
   redibuja.
4. `gdiplus.dll` y `pdh.dll` se cargan dinámicamente (`LoadLibraryW` +
   `GetProcAddress`), así que el enlazado solo necesita las import libs
   básicas de Windows y funciona igual con el toolchain GNU que con MSVC.
5. El icono (`assets/rendimiento.ico`) se incrusta como recurso del ejecutable
   con rcedit y se carga en tiempo de ejecución con `LoadImageW`; el mismo
   recurso usan las ventanas, la bandeja del sistema, los accesos directos y
   el instalador.
6. El instalador es un ejecutable independiente que lleva el widget
   incrustado (`include_bytes!`). Copia los archivos a
   `%LOCALAPPDATA%\Programs\Rendimiento`, crea los accesos directos con
   `IShellLinkW`/`IPersistFile`, escribe la entrada de *Aplicaciones
   instaladas* en `HKCU` y, al desinstalar, se copia a `%TEMP%` para poder
   borrarse a sí mismo y a la carpeta de instalación.

## Notas

- La GPU se lee del contador de rendimiento de Windows; funciona con drivers
  WDDM 2.0 o superiores (cualquier Windows 10/11 actual). Si tu equipo no lo
  expone, verás el widget con CPU, memoria, red y batería.
- Si activas «Permitir clic a través» y luego quieres volver atrás, tienes
  varias vías:
  1. **Clic derecho sobre el propio widget**: siempre abre el menú de
     configuración; si el «clic a través» estaba activo, además lo desactiva
     de inmediato para que puedas volver a moverlo y editarlo.
  2. Pulsa `Ctrl + Alt + L` (o `Ctrl + Alt + Mayús + L` si el primero está
     ocupado).
  3. **Clic derecho en el icono de la bandeja del sistema** (junto al reloj;
     en Windows 11 puede estar dentro de la flecha `^`; puedes arrastrarlo a
     la barra para tenerlo siempre a la vista) y elige *Quitar «clic a
     través» (recuperar widget)*, o haz **doble clic** en el icono.
  4. Abre otra vez `Rendimiento.exe`: la copia nueva no se duplica, solo le
     pide a la que está en marcha que salga del modo «clic a través» y vuelva
     al frente.
  5. Reinicia el widget: el estado «clic a través» nunca se guarda.
  Al activar el modo, el icono de la bandeja muestra además un aviso
  recordando cómo recuperarlo (si Windows tiene las notificaciones activas).
- La opacidad también se puede cambiar con la rueda del ratón (en algunos
  equipos Windows solo envía la rueda a la ventana activa; en ese caso usa el
  menú contextual, que siempre está disponible con clic derecho).

## Verificar la descarga y confiar en el ejecutable

El código fuente es público y cualquiera puede compilarlo. Cada versión
publicada incluye `SHA256SUMS.txt` con las huellas del instalador y del widget.
Guárdalo junto a los archivos descargados y compruébalos en PowerShell:

```powershell
Get-Content .\SHA256SUMS.txt
Get-ChildItem .\Rendimiento.exe, .\Rendimiento-Setup-1.0.0.exe |
  ForEach-Object { "$((Get-FileHash $_ -Algorithm SHA256).Hash.ToLower())  $($_.Name)" }
```

Las dos líneas deben coincidir exactamente con `SHA256SUMS.txt`. Si alguna no
coincide, no ejecutes el archivo. Huellas de la versión 1.0.0 incluidas en
`dist/SHA256SUMS.txt`:

```text
1980029f17e7eac442ea9919a51a1251e5b4cfc7cfe3bf3560b37eccbf24d165  Rendimiento.exe
9298527aadcf5037c8a9b465fed2bbd7b57014e0b5229a68c51d201076381672  Rendimiento-Setup-1.0.0.exe
```

Si compilas tú mismo los ejecutables, las huellas pueden variar ligeramente
(versión exacta de Rust, enlazador y recursos incrustados). Lo importante es
que el archivo que uses salga de una compilación del código publicado o de una
*Release* cuyo `SHA256SUMS.txt` coincida.

- **Sin secretos**: el repositorio no contiene claves privadas, tokens ni
  contraseñas. Las credenciales de confianza que se publican son públicas: la
  huella SHA-256 de los ejecutables, la licencia, la identidad del autor y,
  cuando las generes, las claves **públicas** SSH/GPG y sus huellas (ver
  [docs/PUBLICAR.md](docs/PUBLICAR.md)).
- **Firma de código**: ni el widget ni el instalador están firmados con
  Authenticode (los certificados son de pago), por lo que SmartScreen puede
  avisar la primera vez. Verifica el SHA-256 o compílalos tú mismo.
- **Privacidad**: el programa no tiene código de red, no envía telemetría y no
  pide permisos de administrador. Solo escribe `config.ini` en tu perfil y, si
  lo activas, la entrada `RendimientoWidget` de la clave `Run` del usuario.
  Además, el instalador crea —solo para tu usuario— la carpeta
  `%LOCALAPPDATA%\Programs\Rendimiento`, los accesos directos del menú Inicio
  (y del escritorio si lo eliges) y la entrada `RendimientoWidget` en
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall` para aparecer en
  *Aplicaciones instaladas*. Todo se deshace al desinstalar.

## Licencia

**MIT** © 2026 Juan Gabriel Soto ([@juan5440](https://github.com/juan5440)).
Consulta [LICENSE](LICENSE). En resumen: puedes usar, copiar, modificar y
redistribuir el programa, también con fines comerciales, conservando el aviso
de copyright y de licencia. Los iconos de terceros en `docs/icons/` tienen sus
propias licencias y marcas (ver [docs/icons/LEEME.md](docs/icons/LEEME.md)).
Para vulnerabilidades, consulta [SECURITY.md](SECURITY.md).
