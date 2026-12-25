# Publicar en GitHub: licencias y credenciales de confianza

Guía práctica para subir **Rendimiento** a GitHub como software libre, elegir
e incorporar su licencia y publicar las credenciales y pruebas que dan
confianza a quien descarga el ejecutable.

> Esta guía es orientación práctica, no asesoría legal. Las licencias de
> software libre son textos estándar: se eligen y se incluyen; no hay que
> comprarlas, registrarse ni pedir permiso a nadie.

## Índice

1. [Antes de publicar](#1-antes-de-publicar)
2. [Cómo obtener y aplicar una licencia libre](#2-cómo-obtener-y-aplicar-una-licencia-libre)
3. [Crear el repositorio y subirlo a GitHub](#3-crear-el-repositorio-y-subirlo-a-github)
4. [Publicar una versión (Release) verificable](#4-publicar-una-versión-release-verificable)
5. [Credenciales y pruebas que dan confianza](#5-credenciales-y-pruebas-que-dan-confianza)
6. [Checklist final](#6-checklist-final)
7. [Enlaces útiles](#7-enlaces-útiles)

## 1. Antes de publicar

Repasa que el repositorio esté limpio y completo:

- [x] `LICENSE` en la raíz (MIT).
- [x] `Cargo.toml` con `license = "MIT"`, `authors`, `description` y
      `readme`; descomenta `repository` con la URL de tu repositorio.
- [x] Cabecera `// SPDX-License-Identifier: MIT` en cada archivo de `src/` y de
      `installer/src/`.
- [x] `README.md` con descripción, descarga, captura, iconos, enlace a las
      guías y licencia.
- [x] `docs/USUARIO.md`, `docs/INSTALACION.md`, `docs/PUBLICAR.md` y
      `docs/icons/LEEME.md`.
- [x] `SECURITY.md` con la política de reporte de vulnerabilidades.
- [x] `assets/rendimiento.ico`, `assets/app.manifest`, `scripts/make-icon.ps1`,
      `scripts/build.ps1` e `installer/` (crate del instalador).
- [x] `dist/Rendimiento.exe`, `dist/Rendimiento-Setup-1.0.0.exe` y
      `dist/SHA256SUMS.txt`.
- [x] `.gitignore` excluye `/target`, `/installer/target`,
      `/installer/payload`, `/tools` (rcedit descargado) y archivos temporales.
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

## 2. Cómo obtener y aplicar una licencia libre

### 2.1. De dónde salen las licencias

Las licencias aprobadas por la OSI y la FSF son **textos estándar gratuitos**.
No se solicitan ni se tramitan: se descarga el texto oficial, se guarda como
`LICENSE` en la raíz del repositorio y se declara en `Cargo.toml` y en las
cabeceras del código.

Fuentes fiables de los textos:

| Fuente | Para qué sirve |
| --- | --- |
| <https://choosealicense.com/> | Comparador en lenguaje sencillo y textos descargables (MIT, Apache-2.0, GPL-3.0…). |
| <https://opensource.org/licenses> | Lista de licencias aprobadas por la OSI y enlaces al texto oficial. |
| <https://spdx.org/licenses/> | Identificadores cortos (`MIT`, `Apache-2.0`, `GPL-3.0-or-later`) para cabeceras y `Cargo.toml`. |
| <https://www.gnu.org/licenses/> | Textos oficiales de la FSF (GPL, LGPL, AGPL). |
| <https://www.apache.org/licenses/LICENSE-2.0> | Texto oficial de Apache 2.0. |
| <https://creativecommons.org/licenses/by/4.0/> | Para documentación o imágenes, si quieres una licencia específica para ellas (opcional: por defecto este proyecto licencia también la documentación bajo MIT). |

GitHub también puede añadir la licencia por ti: al crear el repositorio elige
*Choose a license* (te crea el archivo `LICENSE`), o en un repositorio
existente pulsa **Add file → Create new file**, escribe `LICENSE`, selecciona
*Choose a license template* y confirma. GitHub detecta el archivo y muestra la
licencia en la barra lateral del repositorio (*MIT license*).

### 2.2. Qué licencia usa este proyecto: MIT

Ya está aplicada:

- `LICENSE` contiene el texto MIT completo con
  `Copyright (c) 2026 Juan Gabriel Soto`.
- `Cargo.toml` declara `license = "MIT"`.
- Cada `.rs` empieza con `// SPDX-License-Identifier: MIT`.
- El `README.md` y las guías enlazan a `LICENSE`.

MIT permite usar, copiar, modificar, fusionar, publicar, distribuir,
sublicenciar y vender copias del software, también con fines comerciales,
siempre que se mantenga el aviso de copyright y de permiso en las copias o
partes sustanciales. Es la opción más sencilla para un proyecto pequeño y
encaja con que este proyecto no tenga dependencias ni patentes propias.

### 2.3. Si prefieres otra licencia

| Licencia | Apropiada si quieres… | Qué cambia en el repo |
| --- | --- | --- |
| **MIT** (actual) | Máxima adopción y simplicidad. | Nada. |
| **Apache-2.0** | Añadir concesión explícita de patentes. | Sustituye `LICENSE` por el texto de <https://www.apache.org/licenses/LICENSE-2.0>; `license = "Apache-2.0"`; SPDX `Apache-2.0`; añade `NOTICE` si hay atribuciones de terceros. |
| **MIT OR Apache-2.0** | Lo habitual en el ecosistema Rust (elija quien integra). | Guarda `LICENSE-MIT` y `LICENSE-APACHE`; `license = "MIT OR Apache-2.0"`; SPDX `MIT OR Apache-2.0`; menciona ambas en el README. |
| **GPL-3.0-or-later** | Copyleft: quien distribuya versiones modificadas debe publicarlas con GPL. | Sustituye `LICENSE` por <https://www.gnu.org/licenses/gpl-3.0.txt>; `license = "GPL-3.0-or-later"`; SPDX `GPL-3.0-or-later`. |

Pasos para cambiar de licencia en este repositorio:

1. Descarga el texto oficial y sustituye o añade los archivos `LICENSE*`.
2. Actualiza `license` en `Cargo.toml`.
3. Cambia la cabecera SPDX de los `src/*.rs` (`SPDX-License-Identifier: …`).
4. Actualiza la sección *Licencia* del `README.md`, de `docs/USUARIO.md` y la
   frase de `SECURITY.md` si menciona MIT.
5. Corre `cargo test` y haz commit.

### 2.4. Terceros y atribuciones

- **Dependencias**: `Cargo.toml` no tiene ningún crate, así que no hay
  avisos de terceros que distribuir.
- **Sistema operativo**: el ejecutable enlaza bibliotecas de Windows y llama a
  sus API (GDI+, PDH, IP Helper…). Eso es uso normal del sistema operativo,
  no incorpora código de terceros al proyecto.
- **Herramientas de compilación**: Rust y su biblioteca estándar se usan para
  compilar; no obligan a cambiar tu licencia. Para incrustar icono, manifiesto
  y versión, `scripts/build.ps1` descarga **rcedit v2.0.0** (MIT) en `tools/`,
  que no se versiona ni forma parte de los ejecutables. Si algún día añades un
  crate, revisa su licencia y añade un `NOTICE`/créditos si lo exige
  (MIT/BSD suelen pedir conservar el aviso de copyright; Apache-2.0, su
  `NOTICE`).
- **Documentación e imágenes**: `docs/preview.png` es una captura propia del
  widget; `docs/icon.png` y `assets/rendimiento.ico` son diseño propio.
  `docs/icons/` incluye iconos de **Simple Icons** (CC0 1.0) y **Devicon**
  (MIT) sin modificar salvo el color de relleno, además de SVG propios; se usan
  solo para identificar tecnologías y herramientas. El detalle y las licencias
  están en `docs/icons/LEEME.md`, y en el README se aclara que las marcas
  pertenecen a sus titulares.

## 3. Crear el repositorio y subirlo a GitHub

### 3.1. Inicializar Git en local

Git para Windows debe estar instalado. En la carpeta `rendimiento-widget/`:

```powershell
git init -b main
git config user.name "Juan Gabriel Soto"
git config user.email "juansoto1.4.94@gmail.com"
git add .
git status
git commit -m "Rendimiento 1.0.0: widget ligero de rendimiento para Windows 11"
```

`git status` no debe mostrar `target/` ni `config.ini`. El `.gitignore` ya
excluye `/target`; la configuración vive en `%APPDATA%`, fuera del
repositorio.

### 3.2. Crear el repositorio vacío en GitHub

En <https://github.com/new>:

- **Repository name**: `rendimiento-widget`
- **Description**: `Widget de rendimiento (CPU, RAM, GPU, red y batería) para Windows 11, en Rust sin dependencias`
- Visibilidad: **Public**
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
`docs/USUARIO.md` y `Cargo.toml` (`repository`).

También puedes subir el contenido desde la web con **Add file → Upload files**
(no subas `target/`). Para el ejecutable y los archivos binarios GitHub
recomienda usar Git o *Releases*.

### 3.4. Ajustes recomendados del repositorio

- **About** (engranaje a la derecha): descripción, *website* si tienes y
  *topics*: `rust`, `windows`, `windows-11`, `widget`, `system-monitor`,
  `gdiplus`, `performance-monitor`.
- **Settings → Security**: activa *Private vulnerability reporting* (para que
  funcione el aviso privado de `SECURITY.md`) y *Dependabot alerts*.
- **Settings → Branches**: protege `main` (al menos impide *force push* y
  borrado de la rama).
- **Settings → General → Social preview**: sube una captura (por ejemplo
  `docs/preview.png`) como imagen del repositorio.
- En el perfil de GitHub, activa **2FA** y verifica tu correo.

## 4. Publicar una versión (Release) verificable

Una *Release* es lo que descargan los usuarios y debe incluir el **instalador**,
el widget portátil, sus huellas SHA-256 y las notas de la versión. La página de
descarga del README apunta a:

- `https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento-Setup-1.0.0.exe`
- `https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento.exe`

Para que esos enlaces funcionen, los nombres de los adjuntos deben ser
exactamente `Rendimiento-Setup-<versión>.exe` y `Rendimiento.exe`, y la
*Release* debe estar marcada como la última (*latest*).

```powershell
# 1) Compilar, incrustar icono/manifiesto/versión y regenerar dist\ y huellas
powershell -ExecutionPolicy Bypass -File scripts\build.ps1
Get-Content .\dist\SHA256SUMS.txt

# 2) Confirmar que no hay cambios pendientes y versionar (idealmente con -s)
git status
git add -A
git commit -m "Rendimiento 1.0.0"
git push origin main
git tag -a v1.0.0 -m "Rendimiento 1.0.0"
git push origin v1.0.0
```

Si la etiqueta ya existía y se rehace la versión:

```powershell
git tag -d v1.0.0
git push origin :refs/tags/v1.0.0
git tag -a v1.0.0 -m "Rendimiento 1.0.0"
git push origin v1.0.0
```

Después, crea la *Release* en GitHub (**Releases → Draft a new release**):

- *Choose a tag*: `v1.0.0`.
- *Release title*: `Rendimiento 1.0.0`.
- Descripción: novedades, requisitos (Windows 10/11 x64), pasos de instalación,
  huellas SHA-256, enlaces a `docs/INSTALACION.md` y `SECURITY.md`, y, si las
  tienes, tus claves públicas/huellas.
- Adjunta como binarios: `Rendimiento-Setup-1.0.0.exe`, `Rendimiento.exe` y
  `SHA256SUMS.txt`.
- Marca *Set as the latest release* y publica.

También se puede hacer por línea de comandos con GitHub CLI
(`gh release create v1.0.0 dist\Rendimiento-Setup-1.0.0.exe dist\Rendimiento.exe dist\SHA256SUMS.txt --title "Rendimiento 1.0.0" --notes-file notas.md --latest`)
o con la API REST (`POST /repos/<usuario>/<repo>/releases` y subida de cada
adjunto a `uploads.github.com`). En cualquier caso, al terminar comprueba que
los enlaces públicos de descarga y la insignia de versión del README cargan
sin iniciar sesión.

Los archivos de `dist/` del repositorio sirven de copia y de referencia para
las huellas; los usuarios deberían descargar preferentemente los de la
*Release*.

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
- `LICENSE`: `Copyright (c) 2026 Juan Gabriel Soto`.
- `Cargo.toml`: `authors = ["Juan Gabriel Soto <juansoto1.4.94@gmail.com>"]`.
- `SECURITY.md`: correo de contacto para vulnerabilidades.
- Perfil de GitHub con nombre, foto y correo verificado. Si no quieres
  exponer tu correo personal, usa el correo `@users.noreply.github.com` que
  GitHub te ofrece en *Settings → Emails*.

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
git tag -s v1.0.0 -m "Rendimiento 1.0.0"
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

### 5.5. Huellas SHA-256 de los ejecutables

`dist/SHA256SUMS.txt` permite a cualquier usuario comprobar que descargó el
mismo binario que publicaste. Incluye una línea por archivo:

```powershell
Get-Content .\SHA256SUMS.txt
Get-ChildItem .\Rendimiento.exe, .\Rendimiento-Setup-1.0.0.exe |
  ForEach-Object { "$((Get-FileHash $_ -Algorithm SHA256).Hash.ToLower())  $($_.Name)" }
```

- Regenera el archivo cada vez que recompiles: lo hace
  `scripts\build.ps1` (y se documenta en `docs/INSTALACION.md`, sección 4.2).
- Adjúntalo siempre en las *Releases* junto al instalador y al widget, y pega
  su contenido en las notas de la versión.
- Comprueba también que el `Rendimiento.exe` que queda instalado en
  `%LOCALAPPDATA%\Programs\Rendimiento\` tiene la misma huella que el adjunto.
- Si usas GitHub Actions para compilar, puedes añadir además *artifact
  attestations* (`actions/attest-build-provenance`) y verificar con
  `gh attestation verify Rendimiento.exe -R juan5440/rendimiento-widget`;
  es opcional y requiere crear el flujo de trabajo `.github/workflows/`.

### 5.6. Firma de código de Windows (Authenticode)

El ejecutable no está firmado con Authenticode; por eso SmartScreen muestra
un aviso la primera vez. Un certificado de firma de código **no es gratuito**
en general (los emiten autoridades de certificación como Sectigo, DigiCert o
GlobalSign, o servicios como Azure Trusted Signing). Opciones:

- **SignPath Foundation**: firmado gratuito para proyectos de código abierto
  que cumplan sus requisitos (<https://signpath.org/>).
- **Certificado autofirmado**: solo sirve para pruebas; no elimina el aviso de
  SmartScreen en otros equipos.
- **Mientras no haya firma**: publica el código fuente, el SHA-256 y las
  instrucciones de compilación; y explica en el README que el aviso de
  SmartScreen se debe a que no hay certificado de pago.

### 5.7. Otras pruebas de confianza

- **Política de seguridad** visible (`SECURITY.md`) y reporte privado activado.
- **Historial y etiquetas firmadas**; commits pequeños y con mensajes claros.
- **Pruebas automáticas** (`cargo test`) y, si quieres, un flujo de GitHub
  Actions que ejecute `cargo test` y `cargo build --release` en cada push.
- **Declaración de privacidad** en el README y en `docs/USUARIO.md`: la app
  no usa la red ni envía telemetría.
- **Sin binarios opacos**: los dos `.exe` publicados se pueden reproducir desde
  el código con `scripts\build.ps1`; las únicas copias binarias versionadas son
  `dist/Rendimiento.exe` y `dist/Rendimiento-Setup-1.0.0.exe` (el widget
  incrustado en el instalador es el mismo `Rendimiento.exe`), y sus huellas
  están publicadas en `dist/SHA256SUMS.txt`.

## 6. Checklist final

- [ ] `LICENSE` correcto y `license` en `Cargo.toml`.
- [ ] Cabeceras SPDX en todos los `.rs`.
- [ ] README con enlaces a las guías, licencia y autor.
- [ ] `SECURITY.md` con contacto real y reporte privado activado en GitHub.
- [ ] Sin secretos ni datos personales en el árbol ni en el historial.
- [ ] 2FA activado en GitHub.
- [ ] Clave SSH (autenticación) y clave de firma (commits/etiquetas)
      registradas en GitHub; **privadas** fuera del repositorio.
- [ ] Huella de la clave pública publicada en las notas de versión/README.
- [ ] `dist/SHA256SUMS.txt` regenerado (incluye widget e instalador) y adjunto
      en la *Release* junto a ambos ejecutables.
- [ ] Etiqueta `v1.0.0` (idealmente firmada) y *Release* publicada como
      *latest*; enlaces de descarga del README comprobados.
- [ ] Ramas protegidas y alertas de seguridad activadas.

## 7. Enlaces útiles

- Git para Windows: <https://git-scm.com/download/win>
- GitHub: crear repositorio: <https://github.com/new>
- GitHub: claves SSH y GPG: <https://github.com/settings/keys>
- GitHub: Releases: <https://docs.github.com/es/repositories/releasing-projects-on-github>
- GitHub: firmar commits: <https://docs.github.com/es/authentication/managing-commit-signature-verification>
- Elección de licencia: <https://choosealicense.com/>
- OSI (licencias aprobadas): <https://opensource.org/licenses>
- SPDX (identificadores): <https://spdx.org/licenses/>
- GnuPG / Gpg4win: <https://www.gpg4win.org/>
- SignPath Foundation (firma de código para OSS): <https://signpath.org/>
