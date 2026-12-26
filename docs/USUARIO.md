# Guía de usuario · Rendimiento

Guía completa para usar el widget **Rendimiento** en Windows 10/11 de 64 bits.
Si solo quieres instalarlo, consulta [INSTALACION.md](INSTALACION.md). Para
Linux, consulta [LINUX.md](LINUX.md). Para saber cómo se publica y con qué
licencia, consulta [PUBLICAR.md](PUBLICAR.md).

> La versión para **Linux** comparte la misma interfaz, opciones y menú
> contextual (con *Iniciar con la sesión* en lugar de *Iniciar con Windows*, y
> sin «clic derecho» sobre el widget cuando el «clic a través» está activo).
> Esta guía describe Windows; para Linux usa [LINUX.md](LINUX.md).

## Índice

1. [Qué es y qué muestra](#qué-es-y-qué-muestra)
2. [Primeros pasos](#primeros-pasos)
3. [Leer el widget](#leer-el-widget)
4. [Moverlo y ajustar la opacidad](#moverlo-y-ajustar-la-opacidad)
5. [Menú contextual (clic derecho)](#menú-contextual-clic-derecho)
6. [Modo «clic a través» y cómo recuperarlo](#modo-clic-a-través-y-cómo-recuperarlo)
7. [Bandeja del sistema e inicio con Windows](#bandeja-del-sistema-e-inicio-con-windows)
8. [Configuración](#configuración)
9. [Preguntas frecuentes y solución de problemas](#preguntas-frecuentes-y-solución-de-problemas)
10. [Privacidad](#privacidad)
11. [Desinstalación](#desinstalación)
12. [Licencia y créditos](#licencia-y-créditos)

## Qué es y qué muestra

**Rendimiento** es un widget de escritorio ligero con una tarjeta de cristal
semitransparente que muestra en tiempo real:

- **CPU**: anillo con porcentaje de uso y un color que pasa de cian a ámbar y a
  rojo según la carga.
- **Memoria RAM**: porcentaje, barra morada y «usado de total» en GB.
- **GPU**: porcentaje y barra verde, con el mismo criterio que el Administrador
  de tareas (se oculta si tu equipo no expone el contador).
- **Red**: velocidad de subida (↑) y de bajada (↓) en B/s, KB/s o MB/s.
- **Batería**: icono y porcentaje (verde mientras carga, rojo con un 20 % o
  menos). Se oculta en equipos de escritorio sin batería.

No tiene ventana principal ni aparece en la barra de tareas: vive en el
escritorio y en la bandeja del sistema. No se conecta a Internet ni envía
datos.

Requisitos en Windows: Windows 10 u 11 de 64 bits (probado en Windows 11 25H2,
pantalla al 125 %). No requiere permisos de administrador ni instalar nada
más. En Linux, consulta los requisitos en [LINUX.md](LINUX.md) (X11 y
`x86_64`).

## Primeros pasos

1. Descarga `Rendimiento-Setup-1.1.0.exe` de la página de *Releases* de GitHub
   (o `Rendimiento.exe` si prefieres no instalar nada) y, si quieres, verifica
   su SHA-256 con `SHA256SUMS.txt` (ver [INSTALACION.md](INSTALACION.md)).
2. Si usas el **instalador**, ábrelo con doble clic: no pide administrador;
   elige las casillas (*Iniciar con Windows*, acceso directo en el escritorio,
   abrir al terminar) y pulsa **Instalar**. Crea accesos directos con el icono
   de la aplicación, la registra en *Aplicaciones instaladas* y abre el widget.
   Si usas la **versión portátil**, abre `Rendimiento.exe` con doble clic.
3. Si Windows SmartScreen muestra un aviso («Windows ha protegido tu PC»), es
   porque ni el instalador ni el ejecutable están firmados con un certificado
   de pago: pulsa *Más información* → *Ejecutar de todas formas* solo tras
   verificar el SHA-256.
4. En unos segundos aparece la tarjeta en la esquina superior derecha del
   escritorio y el icono de la aplicación en la bandeja del sistema.
5. La configuración (posición, opacidad, «siempre encima») se guarda en
   `%APPDATA%\RendimientoWidget\config.ini` y se restaura en el siguiente
   arranque. Si usaste el instalador, el programa queda en
   `%LOCALAPPDATA%\Programs\Rendimiento\Rendimiento.exe`.

## Leer el widget

| Zona | Qué verás |
| --- | --- |
| Arriba a la izquierda | Indicador luminoso y título `RENDIMIENTO`. |
| Arriba a la derecha | Icono y porcentaje de la batería (solo si hay batería). |
| Centro izquierda | Anillo de CPU: cifra grande y la etiqueta `CPU`. El arco y la cifra cambian con la carga. |
| Centro derecha (arriba) | `Memoria`, porcentaje, barra y «X.X de Y.Y GB». |
| Centro derecha (abajo) | `GPU`, porcentaje y barra. |
| Abajo | Tráfico de red: `↑` subida en cian y `↓` bajada en verde. |

Notas de interpretación:

- **CPU**: el color del anillo es cian por debajo del 65 %, pasa a ámbar entre
  el 65 % y el 85 % y a rojo por encima del 85 %.
- **GPU**: se muestra el motor más cargado, igual que el Administrador de
  tareas. Si no aparece la fila, tu equipo no expone el contador
  `\GPU Engine(*)\Utilization Percentage` (drivers muy antiguos).
- **Red**: se suman las interfaces activas (Wi-Fi, Ethernet, etc.) excluyendo
  loopback y túneles. En reposo es normal ver `0 B/s`; la cifra se actualiza
  cada segundo. Si una descarga va a 600 KB/s, verás aproximadamente eso en
  `↓`.
- Los valores cambian suavemente (animación *ease-out* de 0,25 s) solo cuando
  algún dígito visible cambia. Si nada cambia, el widget no se redibuja.

## Moverlo y ajustar la opacidad

- **Mover**: mantén pulsado el botón izquierdo sobre el widget y arrástralo a
  la posición que quieras. La posición se guarda al soltar.
- **Opacidad / transparencia** (de 20 % a 100 %):
  - **Rueda del ratón** sobre el widget: ±5 % por muesca.
  - **Mayús + rueda**: ±1 % (ajuste fino).
  - **Menú contextual** (clic derecho): muestra *Opacidad actual: NN %*,
    *Más opaco (+5 %)*, *Más transparente (-5 %)* y el submenú *Ajuste fino y
    valores (20 % a 100 %)* con pasos de ±1 % y 17 valores predefinidos
    (100 %, 95 %, 90 %… hasta 20 %). El valor activo aparece marcado con ✓.
    En el 20 % las opciones de bajar opacidad se desactivan; en el 100 %, las de
    subir.
  - En algunos equipos Windows solo entrega la rueda a la ventana activa; si
    la rueda no responde, usa el menú contextual.
- **Buena combinación**: 80 %–90 % para uso normal; 50 %–60 % si quieres que
  llame menos la atención.
- **Restablecer posición**: en el menú contextual, *Restablecer posición* lo
  devuelve a la esquina superior derecha.

## Menú contextual (clic derecho)

Haz clic derecho sobre el widget (o sobre su icono en la bandeja del sistema)
para abrir el menú:

| Opción | Qué hace |
| --- | --- |
| **Siempre encima** | Mantiene el widget por delante del resto de ventanas. Con la marca ✓ está activado. |
| **Permitir clic a través** / **Quitar «clic a través» (recuperar widget)** | Activa o desactiva el modo «clic a través». Cuando está activo muestra ✓ y el texto cambia a *Quitar…*. |
| **Iniciar con Windows** | Registra o quita el inicio automático al encender el equipo. |
| **Opacidad actual: NN %** | Fila informativa (no se puede pulsar). |
| **Más opaco (+5 %)** | Aumenta la opacidad un 5 %. |
| **Más transparente (-5 %)** | Reduce la opacidad un 5 %. |
| **Ajuste fino y valores (20 % a 100 %)** | Submenú con *Más opaco (+1 %)*, *Más transparente (-1 %)* y los valores 100 %, 95 %… hasta 20 % (✓ en el actual). |
| **Restablecer posición** | Devuelve el widget a la esquina superior derecha. |
| **Salir** | Cierra el widget guardando la configuración. |

No hay atajos de teclado: toda la interacción es con el ratón (arrastrar, rueda
y clic derecho o icono de la bandeja). En Linux, *Iniciar con Windows* aparece
como *Iniciar con la sesión*.

## Modo «clic a través» y cómo recuperarlo

Al activar **Permitir clic a través**, el widget sigue visible pero los clics
del ratón lo atraviesan: puedes pulsar, seleccionar y arrastrar en las ventanas
que tenga debajo. Solo los **clics izquierdos** pasan de largo.

El modo **no se guarda** en la configuración: si cierras o reinicias el
widget, vuelve a estar operativo.

### Cómo recuperarlo (por orden de facilidad)

1. **Clic derecho sobre el propio widget**: siempre abre el menú contextual,
   incluso con el «clic a través» activo. Además, desactiva el modo en ese
   momento para que puedas moverlo y editarlo. (El clic derecho no llega a la
   ventana que haya debajo.)
2. **Icono de la bandeja del sistema** (junto al reloj; en Windows 11 puede
   estar dentro de la flecha `^`):
   - **Doble clic**: quita el «clic a través» y trae el widget al frente.
   - **Clic derecho**: abre el mismo menú contextual; elige *Quitar «clic a
     través» (recuperar widget)*.
   - Puedes arrastrar el icono fuera de la flecha `^` para tenerlo siempre a
     la vista.
3. **Abrir otra vez `Rendimiento.exe`**: no se crea una segunda copia; la
   instancia que ya está en marcha sale del modo «clic a través» y vuelve al
   frente. Es útil si usas un acceso directo en el escritorio o en el menú
   Inicio.
4. **Reiniciar el widget**: ciérralo desde el Administrador de tareas
   (`Rendimiento.exe`) y ábrelo de nuevo; el modo no persiste.

Al activar el modo, el icono de la bandeja muestra un aviso recordando estas
vías (si tienes las notificaciones de Windows activadas).

## Bandeja del sistema e inicio con Windows

- El icono de la bandeja es el **icono propio de Rendimiento** (tarjeta oscura
  con anillo degradado y aguja). Su menú contextual es el mismo del widget.
- El instalador crea un acceso directo en el menú Inicio (y opcionalmente en
  el escritorio) con ese mismo icono. Ábrelo para lanzar el widget o volver a
  recuperarlo si está en modo «clic a través».
- **Iniciar con Windows** escribe
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, valor
  `RendimientoWidget`, con la ruta completa del ejecutable. No necesita
  permisos de administrador y solo afecta a tu usuario. La marca ✓ del menú
  indica si está activo.
- Si mueves el ejecutable de carpeta, vuelve a activar *Iniciar con Windows*
  para actualizar la ruta.

## Configuración

Archivo: `%APPDATA%\RendimientoWidget\config.ini` (normalmente
`C:\Users\<usuario>\AppData\Roaming\RendimientoWidget\config.ini`).

```ini
x=1524
y=60
opacity=0.800
topmost=1
```

| Clave | Significado |
| --- | --- |
| `x`, `y` | Posición de la ventana en píxeles físicos. Si no existen, el widget aparece arriba a la derecha. |
| `opacity` | Opacidad entre `0.20` (20 %) y `1.000` (100 %). Por defecto `0.800`. Los valores fuera de rango se ajustan al límite. |
| `topmost` | `1` = siempre encima; `0` = ventana normal (puede quedar tapada). |

- La posición se guarda al terminar de arrastrar; la opacidad y «siempre
  encima», al cambiarlas; todo se vuelve a guardar al salir.
- Para restablecer los valores por defecto, sal del widget (*Salir* en el menú),
  borra `config.ini` y ábrelo de nuevo.
- Si un monitor desaparece y el widget queda fuera de pantalla, se recoloca
  solo; también puedes usar *Restablecer posición*.
- **DPI**: el widget se adapta al escalado de Windows (100 %, 125 %, 150 %…),
  se ve nítido y se reajusta si lo mueves a otro monitor con distinta escala.

## Preguntas frecuentes y solución de problemas

**No veo el widget.**
Comprueba en el Administrador de tareas si `Rendimiento.exe` está en
ejecución. Si lo está, búscalo en la bandeja (flecha `^`), haz doble clic en
su icono o vuelve a abrir `Rendimiento.exe`: se recupera y se trae al frente.

**SmartScreen o el antivirus avisan al abrirlo.**
El ejecutable no está firmado con un certificado de código (son de pago). Es
habitual en proyectos pequeños mantenidos por una sola persona. Verifica el
SHA-256 con `dist/SHA256SUMS.txt` (ver [INSTALACION.md](INSTALACION.md)) o
compílalo tú mismo desde el código fuente (el código es público y se puede
revisar). Si tu antivirus lo pone en cuarentena, añade una excepción solo si
confías en el origen.

**No aparece la fila de GPU.**
Tu equipo no expone el contador de rendimiento de GPU (drivers WDDM antiguos).
El resto de indicadores siguen funcionando.

**La red marca `0 B/s`.**
Es lo normal si no hay tráfico en ese segundo. Se actualiza cada segundo con
la suma de subida y bajada de todas las interfaces activas (Wi-Fi, Ethernet,
etc.). Las descargas por VPN cuentan en la interfaz física y en el túnel, pero
los túneles se excluyen para no duplicar.

**No aparece la batería.**
Se oculta en equipos de escritorio (sin batería) y cuando Windows informa de
un porcentaje desconocido.

**La rueda del ratón no cambia la opacidad.**
Algunos equipos solo envían la rueda a la ventana activa; el widget no roba el
foco a propósito. Usa el menú contextual (clic derecho → *Más opaco* / *Más
transparente* / *Ajuste fino y valores*) o **Mayús + rueda**.

**He activado «clic a través» y ya no puedo tocar el widget.**
Haz **clic derecho sobre el widget**: el menú se abre siempre y el modo se
desactiva. También funcionan el doble clic en el icono de la bandeja, volver a
abrir `Rendimiento.exe` o reiniciarlo. En Linux el clic derecho no llega al
widget mientras el modo está activo: usa el icono de la bandeja o vuelve a
ejecutar `Rendimiento` (ver [LINUX.md](LINUX.md)).

**El widget se queda en la pantalla secundaria que he desconectado.**
Se recoloca solo al detectar el cambio de pantallas; si no, clic derecho →
*Restablecer posición* (o borra `x`/`y` de `config.ini` tras cerrarlo).

**Quiero que consuma aún menos.**
No hay ajuste de frecuencia: ya muestrea una vez por segundo y solo redibuja
cuando cambia algún dígito. Bajar la opacidad no afecta al consumo. El gasto
medido es de ~10–20 ms de CPU por segundo y unos 8 MB de memoria privada.

**¿Puedo tener dos instancias?**
No. Si abres el ejecutable con el widget ya en marcha, la nueva instancia se
cierra y le pide a la existente que salga del «clic a través» y venga al
frente.

## Privacidad

- **No hay conexión de red**: el programa no contiene código para abrir
  sockets ni descargar nada.
- **Sin telemetría ni cuentas**: no se envía ningún dato, ni siquiera
  anónimo.
- **Solo escribe en tu equipo**: `config.ini` en tu perfil y, si lo activas,
  el valor `RendimientoWidget` en la clave `Run` de tu usuario. Si usaste el
  instalador, este crea además `%LOCALAPPDATA%\Programs\Rendimiento` con el
  widget y su desinstalador, los accesos directos del menú Inicio (y del
  escritorio si lo marcaste) y la entrada `RendimientoWidget` en
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall` para aparecer en
  *Aplicaciones instaladas*; el desinstalador lo elimina todo.
- **Sin permisos de administrador**: no toca el registro de sistema, ni
  `Program Files`, ni servicios.
- Las métricas que muestra se leen en el momento de la API de Windows y no se
  guardan en ningún sitio.

## Desinstalación

**Si lo instalaste con el instalador:**

1. Abre **Configuración → Aplicaciones → Aplicaciones instaladas**, busca
   *Rendimiento* y pulsa **Desinstalar** (o ejecuta
   `%LOCALAPPDATA%\Programs\Rendimiento\RendimientoSetup.exe --uninstall`).
2. Elige en la confirmación:
   - **Sí**: desinstala y conserva la configuración.
   - **No**: desinstala y borra también `%APPDATA%\RendimientoWidget\`.
   - **Cancelar**: no hace nada.
3. El desinstalador cierra el widget, borra los archivos de
   `%LOCALAPPDATA%\Programs\Rendimiento`, los accesos directos del menú Inicio
   y del escritorio, el inicio automático y la entrada de *Aplicaciones
   instaladas*.

**Si usas la versión portátil:**

1. Clic derecho en el widget o en el icono de la bandeja → *Salir*.
2. Si activaste *Iniciar con Windows*, desactívalo antes desde el menú (o
   borra el valor `RendimientoWidget` de
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).
3. Borra `Rendimiento.exe` (y el acceso directo si creaste uno).
4. Opcional: borra la carpeta `%APPDATA%\RendimientoWidget` para eliminar
   también la configuración.

## Licencia y créditos

- Autor: **Juan Gabriel Soto** ([@juan5440](https://github.com/juan5440)).
- Licencia: **PolyForm Noncommercial 1.0.0** (ver [LICENSE](../LICENSE)). El
  código es público (*source-available*), pero **no es software libre ni de
  código abierto**: puedes usar, copiar, modificar y redistribuir el programa
  para fines **no comerciales** (uso personal, estudio, investigación,
  organizaciones sin ánimo de lucro, instituciones educativas y organismos
  públicos, entre otros), manteniendo la licencia y el aviso `Required Notice`.
  **Cualquier uso comercial requiere autorización previa y por escrito del
  autor** (`juansoto1.4.94@gmail.com`).
- La versión 1.0.0 se publicó bajo licencia MIT; la 1.1.0 y posteriores se
  distribuyen con PolyForm Noncommercial 1.0.0.
- Hecho en Rust: en Windows sin dependencias externas, solo la API de Windows
  (GDI+, PDH, IP Helper, bandeja del sistema, Registro); en Linux con `x11rb`,
  `tiny-skia`, `ab_glyph` y `libc` (ver [LINUX.md](LINUX.md)).
- El icono de la aplicación es propio. Los iconos de tecnologías y
  herramientas del README son de sus respectivos proyectos (ver
  [icons/LEEME.md](icons/LEEME.md)).
- Para reportar problemas o mejoras, abre un *issue* en GitHub; para
  vulnerabilidades, sigue [SECURITY.md](../SECURITY.md).
