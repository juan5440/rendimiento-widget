# Publicar en GitHub: licencia, credenciales de confianza y Releases

Guía práctica del proyecto **Rendimiento**: qué licencia usa y cómo se aplica,
cómo se sube a GitHub y cómo se publican las credenciales y pruebas que dan
confianza a quien descarga los ejecutables (Windows y Linux).

> Esta guía es orientación práctica, no asesoría legal. La licencia del
> proyecto es **PolyForm Noncommercial 1.0.0** con un aviso de uso comercial:
> el código es público (*source-available*), pero **no es software libre ni de
> código abierto** según la OSI y no se permite su uso comercial sin
> autorización previa y por escrito del titular (ver [LICENSE](../LICENSE)).

## Índice

1. [Antes de publicar](#1-antes-de-publicar)
2. [Licencia del proyecto: PolyForm Noncommercial 1.0.0](#2-licencia-del-proyecto-polyform-noncommercial-100)
3. [Crear el repositorio y subirlo a GitHub](#3-crear-el-repositorio-y-subirlo-a-github)
4. [Publicar una versión (Release) verificable](#4-publicar-una-versión-release-verificable)
5. [Credenciales y pruebas que dan confianza](#5-credenciales-y-pruebas-que-dan-confianza)
6. [Checklist final](#6-checklist-final)
7. [Enlaces útiles](#7-enlaces-útiles)

## 1. Antes de publicar

Repasa que el repositorio esté limpio y completo:

- [x] `LICENSE` en la raíz: **PolyForm Noncommercial 1.0.0**
  (`https://polyformproject.org/licenses/noncommercial/1.0.0`), con la línea
  `Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>`
  y la nota del titular sobre el uso comercial.
- [x] `Cargo.toml` (raíz), `installer/Cargo.toml` y `linux/Cargo.toml` con
      `license = "PolyForm-Noncommercial-1.0.0"`, `authors`, `description` y
      `readme`; `repository` apunta a la URL del repositorio.
- [x] Cabecera `// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0` y
      línea `// Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>`
      en cada archivo de `src/`, `installer/src/` y `linux/src/`.
- [x] `README.md` con descripción, descarga, capturas, iconos, enlace a las
      guías (Windows y Linux) y licencia.
- [x] `docs/USUARIO.md`, `docs/INSTALACION.md`, `docs/LINUX.md`,
      `docs/PUBLICAR.md` y `docs/icons/LEEME.md`.
- [x] `SECURITY.md` con la política de reporte de vulnerabilidades y el alcance
      en Windows y Linux.
- [x] `assets/rendimiento.ico`, `assets/app.manifest`, `scripts/make-icon.ps1`,
      `scripts/build.ps1`, `scripts/build-linux.ps1` e `installer/` (crate del
      instalador).
- [x] `linux/`: crate independiente del widget para Linux (`src/`,
      `packaging/` con `install.sh`, `uninstall.sh`, `.desktop.in`, icono SVG y
      `LEEME.txt`) y `linux/Cargo.lock` versionado.
- [x] `dist/Rendimiento.exe`, `dist/Rendimiento-Setup-1.1.0.exe`,
      `dist/Rendimiento-1.1.0-linux-x86_64.tar.gz` y
      `dist/SHA256SUMS.txt`.
- [x] `.gitignore` excluye `/target`, `/installer/target`, `/installer/payload`,
      `/linux/target`, `/tools` (rcedit descargado) y archivos temporales.
- [x] Ningún archivo con datos personales o secretos: ni claves privadas,
      ni tokens, ni contraseñas, ni `config.ini` de tu equipo.

Comprobación rápida antes de cada `git add`:

```powershell
git status
git diff
# Busca posibles secretos en lo que se va a subir
git grep -n -I -E "PRIVATE KEY|ghp_|github_pat_|password|secret" -- .
```

Si alguna vez subes un secreto por error, **revócalo** (cámbialo o
elimínalo en el proveedor) y después límpialo del historial; borrar el archivo
en un commit nuevo no basta.

## 2. Licencia del proyecto: PolyForm Noncommercial 1.0.0

### 2.1. Qué permite y qué no

La licencia del proyecto es la **PolyForm Noncommercial 1.0.0** (texto oficial
en inglés de [polyformproject.org](https://polyformproject.org/licenses/noncommercial/1.0.0),
identificador SPDX `PolyForm-Noncommercial-1.0.0`). Es una licencia
**source-available** (código disponible), **no** una licencia de software libre
ni de código abierto aprobada por la OSI o la FSF.

| Uso | ¿Permitido? |
| --- | --- |
| Uso personal, estudio, investigación, experimentación, proyectos de aficionado | Sí, sin pedir permiso |
| Organizaciones sin ánimo de lucro, instituciones educativas, organismos públicos, investigación, salud, seguridad, medio ambiente | Sí, sin pedir permiso |
| Copiar, modificar y redistribuir el software para fines no comerciales | Sí, conservando la licencia y la línea `Required Notice` |
| Integrarlo en un producto o servicio que se vende, revenderlo, ofrecer servicios comerciales basados en él o usarlo en una empresa con fines comerciales | **Solo con autorización previa y por escrito del titular** (`juansoto1.4.94@gmail.com`) |

La licencia incluye además una concesión de patentes y una cláusula de
defensa de patentes. Su texto se aplica tal cual; la **nota del titular** que
aparece al final de `LICENSE` (en español) aclara que el uso comercial requiere
autorización previa y por escrito e indica el correo de contacto.

La versión **1.0.0** ya publicada se distribuyó bajo licencia MIT: quien la
obtuvo puede seguir usando esa copia bajo MIT. A partir de la **1.1.0**
(código, binarios, documentación e iconos propios) se aplica PolyForm
Noncommercial 1.0.0. Los iconos de terceros en `docs/icons/` mantienen sus
propias licencias (Simple Icons CC0 1.0, Devicon MIT).

### 2.2. Cómo está aplicada en el repositorio

- `LICENSE` contiene el texto completo de PolyForm Noncommercial 1.0.0, la
  línea `Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>`
  y la nota final «Nota del titular: uso comercial».
- `Cargo.toml`, `installer/Cargo.toml` y `linux/Cargo.toml` declaran
  `license = "PolyForm-Noncommercial-1.0.0"` (el identificador que Cargo y
  SPDX reconocen para esta licencia).
- Todos los `.rs` de `src/`, `installer/src/` y `linux/src/` empiezan con:

  ```rust
  // SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
  // Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>
  ```

- `README.md`, `SECURITY.md`, `docs/USUARIO.md`, `docs/LINUX.md` y el resto de
  guías describen la licencia como PolyForm Noncommercial 1.0.0 y aclaran que
  el uso comercial necesita autorización.
- Los paquetes publicados (`dist/Rendimiento-Setup-1.1.0.exe` y
  `dist/Rendimiento-1.1.0-linux-x86_64.tar.gz`) incluyen o muestran la
  licencia: el paquete Linux lleva `LICENSE` en la raíz y lo instala en
  `~/.local/share/doc/rendimiento-widget/LICENSE`.

### 2.3. Qué hacer si publicas una versión nueva o cambias de licencia

1. Mantén `LICENSE` (con su `Required Notice` y la nota de uso comercial) en la
   raíz del repositorio y en el paquete Linux.
2. Si cambias de licencia en el futuro:
   - sustituye `LICENSE` por el texto nuevo;
   - actualiza `license` en los tres `Cargo.toml`;
   - cambia las cabeceras SPDX y la línea `Required Notice` de todos los `.rs`;
   - actualiza la sección *Licencia* del `README.md`, `docs/USUARIO.md`,
     `docs/LINUX.md`, `SECURITY.md` y esta guía;
   - indica en las notas de la *Release* desde qué versión se aplica;
   - ejecuta `cargo test`, `cargo test --manifest-path installer\Cargo.toml` y
     `cargo test --manifest-path linux/Cargo.toml`, y haz commit.
3. Ten en cuenta que una licencia no es retroactiva: quien ya obtuvo una copia
   bajo la licencia anterior puede seguir usándola con esas condiciones.

### 2.4. Terceros y atribuciones

- **Windows**: el widget y el instalador (`Cargo.toml` e `installer/Cargo.toml`)
  no declaran crates de terceros; solo enlazan bibliotecas del sistema
  operativo Windows (API Win32, GDI+, PDH, IP Helper).
- **Linux**: el crate `linux/` usa `x11rb`, `tiny-skia`, `ab_glyph`, `libc` y
  sus dependencias transitivas, fijadas en `linux/Cargo.lock` (se descargan de
  crates.io al compilar). Revisa sus licencias y conserva los avisos que
  exijan al redistribuir el binario; puedes consultarlas con
  `cargo tree --manifest-path linux/Cargo.toml` y en las fichas de cada crate
  en crates.io. El enlazado estático con musl no cambia la licencia del
  proyecto.
- **Herramientas de compilación**: Rust y PowerShell se usan para compilar; no
  obligan a cambiar la licencia. Para incrustar icono, manifiesto y versión,
  `scripts/build.ps1` descarga **rcedit v2.0.0** (MIT) en `tools/`, que no se
  versiona ni forma parte de los ejecutables.
- **Documentación e imágenes**: `docs/preview.png` es una captura propia del
  widget; `docs/icon.png`, `assets/rendimiento.ico` y
  `linux/packaging/rendimiento-widget.svg` son diseño propio y forman parte del
  proyecto (PolyForm Noncommercial 1.0.0). `docs/icons/` incluye iconos de
  **Simple Icons** (CC0 1.0) y **Devicon** (MIT) sin modificar salvo el color
  de relleno de algunos, además de SVG propios; se usan solo para identificar
  tecnologías y herramientas. El detalle y las licencias están en
  `docs/icons/LEEME.md`, y en el README se aclara que las marcas pertenecen a
  sus titulares.

### 2.5. Si en el futuro quieres otra licencia

No es necesario para el proyecto actual, pero como referencia:

| Licencia | Apropiada si quieres… | Qué cambia en el repo |
| --- | --- | --- |
| **PolyForm Noncommercial 1.0.0** (actual) | Código público solo para uso no comercial; uso comercial con autorización. | Nada. |
| **MIT** | Máxima adopción y uso comercial libre. | Sustituye `LICENSE`, `license` y SPDX por `MIT`. |
| **Apache-2.0** | Uso comercial libre con concesión explícita de patentes. | Texto de <https://www.apache.org/licenses/LICENSE-2.0>, `Apache-2.0` y `NOTICE` si hay atribuciones. |
| **GPL-3.0-or-later** | Copyleft: las versiones modificadas deben publicarse con GPL. | Texto de <https://www.gnu.org/licenses/gpl-3.0.txt> y `GPL-3.0-or-later`. |

## 3. Crear el repositorio y subirlo a GitHub

### 3.1. Inicializar Git en local

Git para Windows debe estar instalado. En la carpeta `rendimiento-widget/`:

```powershell
git init -b main
git config user.name "Juan Gabriel Soto"
git config user.email "juansoto1.4.94@gmail.com"
git add .
git status
git commit -m "Rendimiento 1.1.0: sin atajos, opacidad mínima 20 %, versión Linux y licencia PolyForm Noncommercial"
```

`git status` no debe mostrar `target/`, `linux/target/` ni `config.ini`. El
`.gitignore` ya los excluye; la configuración vive en `%APPDATA%` (Windows) o
en `~/.config` (Linux), fuera del repositorio.

### 3.2. Crear el repositorio vacío en GitHub

En <https://github.com/new>:

- **Repository name**: `rendimiento-widget`
- **Description**: `Widget de rendimiento (CPU, RAM, GPU, red y batería) para Windows 11 y Linux, en Rust`
- Visibilidad: **Public** (necesario para que cualquiera pueda ver el código
  fuente y descargar las *Releases*; público no implica código abierto: la
  licencia es PolyForm Noncommercial 1.0.0).
- **No** marques *Add a README*, *.gitignore* ni *license* (ya existen en
  local y crearían conflictos).
- Crea el repositorio.

### 3.3. Subir con HTTPS o SSH

Con HTTPS (Git Credential Manager abre el navegador para autenticarte; no
pegues contraseñas en la terminal):

```powershell
git remote add origin https://github.com/juan5440/rendimiento-widget.git
git push -u origin main
```

Con SSH (si ya tienes una clave configurada en GitHub, ver
[sección 5.3](#53-autenticación-ssh-y-tokens-pat)):

```powershell
git remote add origin git@github.com:juan5440/rendimiento-widget.git
git push -u origin main
```

Sustituye `juan5440` por tu usuario si es diferente. Si el nombre de usuario
de GitHub no es `juan5440`, cámbialo también en los enlaces del `README.md`,
`docs/USUARIO.md`, `docs/LINUX.md` y `Cargo.toml` (`repository`).

También puedes subir el contenido desde la web con **Add file → Upload files**
(no subas `target/` ni `linux/target/`). Para los binarios y los paquetes
GitHub recomienda usar Git o *Releases*.

### 3.4. Ajustes recomendados del repositorio

- **About** (engranaje a la derecha): descripción, *website* si tienes y
  *topics*: `rust`, `windows`, `windows-11`, `linux`, `x11`, `widget`,
  `system-monitor`, `gdiplus`, `performance-monitor`.
- **Settings → Security**: activa *Private vulnerability reporting* (para que
  funcione el aviso privado de `SECURITY.md`) y *Dependabot alerts*.
- **Settings → Branches**: protege `main` (al menos impide *force push* y
  borrado de la rama).
- **Settings → General → Social preview**: sube una captura (por ejemplo
  `docs/preview.png`) como imagen del repositorio.
- En el perfil de GitHub, activa **2FA** y verifica tu correo.
- Ten en cuenta que GitHub puede detectar `LICENSE` como PolyForm
  Noncommercial 1.0.0 y mostrarla en la barra lateral del repositorio; es una
  licencia *source-available* y GitHub puede indicar que no está aprobada por
  la OSI. Es lo esperado.

## 4. Publicar una versión (Release) verificable

Una *Release* es lo que descargan los usuarios y debe incluir el **instalador
de Windows**, el widget portátil, el **paquete para Linux**, el archivo
`SHA256SUMS.txt` y las notas de la versión. La página de descarga del README
apunta a:

- `https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento-Setup-1.1.0.exe`
- `https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento.exe`
- `https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento-1.1.0-linux-x86_64.tar.gz`
- `https://github.com/juan5440/rendimiento-widget/releases/latest/download/SHA256SUMS.txt`

Para que esos enlaces funcionen, los nombres de los adjuntos deben ser
exactamente esos, y la *Release* debe estar marcada como la última (*latest*).
Los enlaces `/latest/download/...` solo sirven para la *Release* marcada como
*latest*: al publicar la 1.1.0, los enlaces del README deben apuntar a los
nombres nuevos (`Rendimiento-Setup-1.1.0.exe`, etc.) y la *Release* debe ser
*latest*.

```powershell
# 1) Compilar Windows (widget + instalador) y Linux (binario musl + tar.gz),
#    incrustar icono/manifiesto/versión y regenerar dist\ y SHA256SUMS.txt
powershell -ExecutionPolicy Bypass -File scripts\build.ps1
powershell -ExecutionPolicy Bypass -File scripts\build-linux.ps1
Get-Content .\dist\SHA256SUMS.txt

# 2) Confirmar que no hay cambios pendientes y versionar
git status
git add -A
git commit -m "Rendimiento 1.1.0: sin atajos, opacidad mínima 20 %, versión Linux y licencia PolyForm Noncommercial"
git push origin main
git tag -a v1.1.0 -m "Rendimiento 1.1.0"
git push origin v1.1.0
```

Si la etiqueta ya existía y se rehace la versión:

```powershell
git tag -d v1.1.0
git push origin :refs/tags/v1.1.0
git tag -a v1.1.0 -m "Rendimiento 1.1.0"
git push origin v1.1.0
```

Después, crea la *Release* en GitHub (**Releases → Draft a new release**):

- *Choose a tag*: `v1.1.0`.
- *Release title*: `Rendimiento 1.1.0`.
- Descripción: novedades (sin atajos de teclado, opacidad mínima del 20 % con
  valores de 100 % a 20 %, versión para Linux X11, licencia PolyForm
  Noncommercial 1.0.0 y uso comercial solo con autorización), requisitos
  (Windows 10/11 x64; Linux `x86_64` con X11), pasos de instalación, huellas
  SHA-256, enlaces a `docs/INSTALACION.md`, `docs/LINUX.md`, `SECURITY.md` y
  `LICENSE`, y, si las tienes, tus claves públicas/huellas.
- Adjunta como binarios: `Rendimiento-Setup-1.1.0.exe`, `Rendimiento.exe`,
  `Rendimiento-1.1.0-linux-x86_64.tar.gz` y `SHA256SUMS.txt`.
- Marca *Set as the latest release* y publica.

También se puede hacer por línea de comandos con GitHub CLI:

```powershell
gh release create v1.1.0 dist\Rendimiento-Setup-1.1.0.exe dist\Rendimiento.exe dist\Rendimiento-1.1.0-linux-x86_64.tar.gz dist\SHA256SUMS.txt --title "Rendimiento 1.1.0" --notes-file notas.md --latest
```

o con la API REST (`POST /repos/<usuario>/<repo>/releases` con
`"make_latest": "true"` y subida de cada adjunto a `uploads.github.com`). En
cualquier caso, al terminar comprueba que los enlaces públicos de descarga y
la insignia de versión del README cargan sin iniciar sesión.

Los archivos de `dist/` del repositorio sirven de copia y de referencia para
las huellas; los usuarios deberían descargar preferentemente los de la
*Release*. Las versiones anteriores (`v1.0.0`, bajo licencia MIT) permanecen
publicadas en la página de *Releases*; no las borres al publicar la nueva.

## 5. Credenciales y pruebas que dan confianza

"Credenciales" aquí significa **identidad, permisos y pruebas verificables**.
La regla de oro:

- **Se publica**: nombre y correo de autor, licencia, huellas SHA-256, clave
  **pública** SSH/GPG y su huella, etiquetas (*tags*) y commits firmados,
  política de seguridad y contacto.
- **Nunca se publica**: clave **privada** SSH/GPG, contraseñas, códigos de
  recuperación de 2FA, tokens PAT (`ghp_…`, `github_pat_…`) ni archivos de
  credenciales de Git. Una clave privada filtrada permite suplantarte: si
  ocurre, revócala de inmediato.

### 5.1. Identidad del autor

- `git config --global user.name` / `user.email`: los que aparecerán en cada
  commit. En este equipo están como `juan5440` y
  `juansoto1.4.94@gmail.com`.
- `LICENSE`: `Required Notice: Copyright (c) 2026 Juan Gabriel Soto <juansoto1.4.94@gmail.com>`.
- `Cargo.toml`: `authors = ["Juan Gabriel Soto <juansoto1.4.94@gmail.com>"]`.
- `SECURITY.md`: correo de contacto para vulnerabilidades y para solicitar
  autorización de uso comercial.
- Perfil de GitHub con nombre, foto y correo verificado. Si no quieres
  exponer tu correo personal, usa el correo `@users.noreply.github.com` que
  GitHub te ofrece en *Settings → Emails* (y actualiza también `LICENSE` y
  `Cargo.toml`).

### 5.2. Seguridad de la cuenta de GitHub

1. Activa **autenticación en dos pasos** (*Settings → Password and
   authentication → Two-factor authentication*) y guarda los códigos de
   recuperación fuera del repositorio.
2. Verifica tu correo electrónico.
3. Activa *Private vulnerability reporting* y las alertas de seguridad del
   repositorio.
4. Si usas tokens PAT, usa uno **fine-grained** limitado a este repositorio y
   con fecha de caducidad; no lo guardes en archivos del proyecto.

### 5.3. Autenticación SSH y tokens (PAT)

En este equipo aún no hay claves en `%USERPROFILE%\.ssh`; puedes crear una
con el `ssh-keygen` que incluye Git para Windows (PowerShell):

```powershell
# 1) Crear la clave (se recomienda una frase de paso; guarda la clave privada)
ssh-keygen -t ed25519 -C "juansoto1.4.94@gmail.com"

# 2) Ver la clave PÚBLICA
Get-Content "$env:USERPROFILE\.ssh\id_ed25519.pub"
```

Copia la línea completa (empieza por `ssh-ed25519 …`) y pégala en GitHub:
**Settings → SSH and GPG keys → New SSH key**, tipo *Authentication Key*.
Comprueba la conexión y usa la URL SSH:

```powershell
ssh -T git@github.com          # debe saludar con tu usuario
git remote set-url origin git@github.com:juan5440/rendimiento-widget.git
```

- La clave **privada** está en `%USERPROFILE%\.ssh\id_ed25519` (sin `.pub`).
  Nunca la copies al repositorio ni la compartas; vive fuera del proyecto.
- Alternativa HTTPS: Git Credential Manager guarda el token en el
  Administrador de credenciales de Windows. Si creas un PAT a mano en
  *Settings → Developer settings → Personal access tokens*, dale solo permiso
  sobre este repositorio y la caducidad mínima.

### 5.4. Commits y etiquetas firmados (insignia «Verified»)

GitHub muestra una insignia **Verified** en los commits y etiquetas firmados
con una clave registrada en tu cuenta. Da confianza sobre la autoría y la
integridad del código.

**Opción A — firma con clave SSH (solo requiere OpenSSH, ya incluido en Git
para Windows):**

```powershell
# Clave dedicada a firmar (distinta de la de autenticación, recomendable)
ssh-keygen -t ed25519 -f "$env:USERPROFILE\.ssh\id_ed25519_signing" -C "firma commits juansoto1.4.94@gmail.com"

# Decir a Git que firme con esa clave
git config --global gpg.format ssh
git config --global user.signingkey "$env:USERPROFILE/.ssh/id_ed25519_signing.pub"
git config --global commit.gpgsign true
git config --global tag.gpgsign true
```

Copia el contenido de `id_ed25519_signing.pub` y añádelo en GitHub como
**Signing Key** (*Settings → SSH and GPG keys → New SSH key → Key type:
Signing Key*). Después:

```powershell
git log --show-signature -1
git tag -s v1.1.0 -m "Rendimiento 1.1.0"
git push origin main --follow-tags
```

**Opción B — firma con GPG (Gpg4win):**

1. Instala [Gpg4win](https://www.gpg4win.org/) (incluye **Kleopatra** y
   `gpg.exe`).
2. Genera una clave (RSA 4096 o ed25519, con fecha de caducidad razonable):

   ```powershell
   gpg --full-generate-key
   gpg --list-secret-keys --keyid-format=long
   gpg --armor --export TU-ID-DE-CLAVE
   ```

3. Pega el bloque `-----BEGIN PGP PUBLIC KEY BLOCK-----` en GitHub como
   **GPG Key**.
4. Configura Git (sustituye el ID y, si hace falta, la ruta de `gpg.exe`):

   ```powershell
   git config --global user.signingkey TU-ID-DE-CLAVE
   git config --global commit.gpgsign true
   git config --global tag.gpgsign true
   git config --global gpg.program "C:/Program Files (x86)/GnuPG/bin/gpg.exe"
   ```

**Publicar la huella (credencial pública de confianza).** La huella de tu
clave es pública y conviene difundirla fuera del propio GitHub (por ejemplo en
el `README.md`, en las notas de cada *Release* o en tu web), para que quien
verifique un commit pueda comprobar que la clave es la tuya:

```powershell
# Huella de una clave SSH pública
ssh-keygen -lf "$env:USERPROFILE/.ssh/id_ed25519_signing.pub"

# Huella de una clave GPG
gpg --fingerprint TU-ID-DE-CLAVE
```

No inventes ni copies huellas de ejemplo: publica la que genere tu máquina.

### 5.5. Huellas SHA-256 de los ejecutables y del paquete Linux

`dist/SHA256SUMS.txt` permite a cualquier usuario comprobar que descargó los
mismos archivos que publicaste. Incluye una línea por archivo:

```powershell
Get-Content .\SHA256SUMS.txt
Get-ChildItem .\Rendimiento.exe, .\Rendimiento-Setup-1.1.0.exe |
  ForEach-Object { "$((Get-FileHash $_ -Algorithm SHA256).Hash.ToLower())  $($_.Name)" }
```

En Linux:

```bash
sha256sum -c SHA256SUMS.txt   # comprueba los archivos presentes en la carpeta
```

Huellas de la versión 1.1.0:

```text
a896b48886429ed3dd2e93d1fed7eba4c3d3a622a54ce99a9cfdab2b566450c0  Rendimiento.exe
8c09239d75a0f210c14f28652baab65e21f3da45eafc7ab967166fe42b7d969e  Rendimiento-Setup-1.1.0.exe
69495f77936b29f326f1fbbfcc5b862c5284001108ae0abbab1c211f3ac69588  Rendimiento-1.1.0-linux-x86_64.tar.gz
```

- Regenera el archivo cada vez que recompiles: lo hace `scripts\build.ps1`
  (para Windows y, si ya existe, para el `.tar.gz` de Linux) y
  `scripts\build-linux.ps1` (para el `.tar.gz`, conservando las líneas de
  Windows existentes). El orden de `SHA256SUMS.txt` es: `Rendimiento.exe`,
  `Rendimiento-Setup-<versión>.exe` y
  `Rendimiento-<versión>-linux-x86_64.tar.gz`.
- Adjúntalo siempre en las *Releases* junto a los tres archivos, y pega su
  contenido en las notas de la versión.
- Comprueba también que el `Rendimiento.exe` que queda instalado en
  `%LOCALAPPDATA%\Programs\Rendimiento\` tiene la misma huella que el adjunto,
  y que el binario `Rendimiento` dentro del `.tar.gz` coincide con el que se
  ejecutó en Linux.
- Si usas GitHub Actions para compilar, puedes añadir además *artifact
  attestations* (`actions/attest-build-provenance`) y verificar con
  `gh attestation verify Rendimiento.exe -R juan5440/rendimiento-widget`;
  es opcional y requiere crear el flujo de trabajo `.github/workflows/`.

### 5.6. Firma de código de Windows (Authenticode)

El ejecutable no está firmado con Authenticode; por eso SmartScreen muestra
un aviso la primera vez. Un certificado de firma de código **no es gratuito**
en general (los emiten autoridades de certificación como Sectigo, DigiCert o
GlobalSign, o servicios como Azure Trusted Signing). Opciones:

- **Certificado autofirmado**: solo sirve para pruebas; no elimina el aviso de
  SmartScreen en otros equipos.
- **Certificado comercial o servicio de firma**: elimina el aviso si el
  certificado tiene reputación; es de pago y no siempre está al alcance de un
  proyecto pequeño.
- **Mientras no haya firma**: publica el código fuente, el SHA-256 y las
  instrucciones de compilación; y explica en el README que el aviso de
  SmartScreen se debe a que no hay certificado de pago. El binario Linux y el
  `.tar.gz` tampoco están firmados con GPG: la garantía es el SHA-256 y el
  código fuente público (bajo licencia no comercial).

### 5.7. Otras pruebas de confianza

- **Política de seguridad** visible (`SECURITY.md`) y reporte privado activado.
- **Historial y etiquetas firmadas**; commits pequeños y con mensajes claros.
- **Pruebas automáticas**: `cargo test` (2 pruebas),
  `cargo test --manifest-path installer\Cargo.toml` (1 prueba) y
  `cargo test --manifest-path linux/Cargo.toml` (4 pruebas); si quieres, un
  flujo de GitHub Actions que las ejecute en cada push.
- **Declaración de privacidad** en el README, `docs/USUARIO.md` y
  `docs/LINUX.md`: la app no usa la red ni envía telemetría.
- **Sin binarios opacos**: los ejecutables y el paquete publicados se pueden
  reproducir desde el código con `scripts\build.ps1` y
  `scripts\build-linux.ps1`; las únicas copias binarias versionadas están en
  `dist/` (`Rendimiento.exe`, `Rendimiento-Setup-1.1.0.exe` y
  `Rendimiento-1.1.0-linux-x86_64.tar.gz`; el widget incrustado en el
  instalador y el binario del `.tar.gz` son los mismos `Rendimiento.exe` y
  `Rendimiento` compilados), y sus huellas están publicadas en
  `dist/SHA256SUMS.txt`.

## 6. Checklist final

- [ ] `LICENSE` con PolyForm Noncommercial 1.0.0, `Required Notice` y nota de
      uso comercial; `license = "PolyForm-Noncommercial-1.0.0"` en los tres
      `Cargo.toml`.
- [ ] Cabeceras SPDX y `Required Notice` en todos los `.rs` de `src/`,
      `installer/src/` y `linux/src/`.
- [ ] README con enlaces a las guías (Windows y Linux), licencia y autor.
- [ ] `SECURITY.md` con contacto real y reporte privado activado en GitHub.
- [ ] Sin secretos ni datos personales en el árbol ni en el historial.
- [ ] 2FA activado en GitHub.
- [ ] Clave SSH (autenticación) y clave de firma (commits/etiquetas)
      registradas en GitHub; **privadas** fuera del repositorio.
- [ ] Huella de la clave pública publicada en las notas de versión/README.
- [ ] `dist/SHA256SUMS.txt` regenerado (tres líneas: widget, instalador y
      paquete Linux) y adjunto en la *Release* junto a los tres archivos.
- [ ] Etiqueta `v1.1.0` (idealmente firmada) y *Release* publicada como
      *latest*; enlaces de descarga del README comprobados (Windows y Linux).
- [ ] Ramas protegidas y alertas de seguridad activadas.
- [ ] Notas de la *Release* con la licencia, la autorización de uso comercial
      y la huella SHA-256.

## 7. Enlaces útiles

- PolyForm Project (texto oficial y preguntas frecuentes): <https://polyformproject.org/licenses/noncommercial/1.0.0>
- Git para Windows: <https://git-scm.com/download/win>
- GitHub: crear repositorio: <https://github.com/new>
- GitHub: claves SSH y GPG: <https://github.com/settings/keys>
- GitHub: Releases: <https://docs.github.com/es/repositories/releasing-projects-on-github>
- GitHub: firmar commits: <https://docs.github.com/es/authentication/managing-commit-signature-verification>
- SPDX (identificadores, incluido `PolyForm-Noncommercial-1.0.0`): <https://spdx.org/licenses/>
- GnuPG / Gpg4win: <https://www.gpg4win.org/>
