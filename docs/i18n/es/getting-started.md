# Primeros pasos

## Instalación {#install}

Descarga un paquete para tu sistema de la página de
[versiones](https://github.com/sanchezfauste/fauste-audio-inspector/releases)
del proyecto, cuando haya una versión. Hasta entonces, puedes [compilarlo desde
su código
fuente](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Cada paquete trae la ventana, la orden `fauste-inspect` y las licencias. Ninguno
se pone como el programa que abre tu música. Cada archivo tiene al lado un
`.sha256`. Para comprobar una descarga, ejecuta `sha256sum -c <file>.sha256` en
Linux o `shasum -a 256 -c <file>.sha256` en macOS.

Los programas no están firmados, así que Windows y macOS dicen que no saben
quién los ha hecho.

### Linux {#linux}

| Paquete | Instalar | Quitar |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (cualquier distribución) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, y ejecútalo | borra el archivo |
| Archivo comprimido (`.tar.gz`) | extráelo y ejecuta `fauste-audio-inspector` | borra la carpeta |

Para actualizar, instala el paquete nuevo de la misma forma.

- Para ordenadores ARM, elige los archivos con `aarch64`.
- Necesitan un sistema de 2022 o posterior (glibc 2.35 o más nueva).
- A través de un enlace llamado `fauste-inspect`, el AppImage es la orden.

### Windows {#windows}

Abre el `.msi`. Se instala solo para ti y no pide permisos de administrador. Tus
archivos de audio y tus carpetas tendrán entonces el programa en su menú: en
**Abrir con** los archivos, y en el menú de las carpetas (en Windows 11, en
**Mostrar más opciones**).

- **Una ventana azul dice que Windows protegió tu PC:** elige **Más
  información** y después **Ejecutar de todas formas**.
- **Windows 11 lo bloquea y no ofrece ejecutarlo de todas formas:** está
  activado el **Control inteligente de aplicaciones**. No admite excepciones, y
  no deberías desactivarlo por un solo programa: mira antes de qué te protege
  (**Seguridad de Windows › Control de aplicaciones y navegador**).
- **Actualizar:** abre el `.msi` nuevo. **Quitar:** usa la lista de programas
  instalados.

El archivo `.zip` es una alternativa portátil: extráelo y ejecuta
`fauste-audio-inspector.exe`.

### macOS {#macos}

Abre el `.dmg` y arrastra el programa a **Aplicaciones**. La primera vez, macOS
se niega a abrirlo:

1. Elige **OK** (o **Listo**), no moverlo a la papelera.
2. Ve a **Ajustes del Sistema › Privacidad y seguridad**.
3. Junto a su nombre, elige **Abrir igualmente** y escribe tu contraseña.

La orden está dentro del programa: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Para quitarlo, mueve el programa a
la papelera.

## El primer análisis {#the-first-analysis}

1. Abre **Fauste Audio Inspector**.
2. Suelta unos archivos o una carpeta entera en la ventana, o usa **Añadir
   archivos** y **Añadir carpeta**. El análisis empieza al momento.
3. Elige una pista de la lista para ver su resultado, sus razones y su
   espectrograma.

![La lista de pistas, cada una con su resultado](../../images/guide/list.png)

Lo siguiente: [la ventana](window.md) y [qué significa cada
resultado](results.md).

## Formatos {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio y DSD (DSF y DSDIFF).
También se leen MP3, AAC (M4A), Ogg Vorbis y Opus, para decir lo que son.

No se admiten: WavPack en modo híbrido o con más de dos canales, Opus con más de
dos canales, Monkey's Audio con muestras de coma flotante, ni DSD comprimido con
DST.
