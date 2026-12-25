# Primeiros pasos

## Instalación {#install}

Descarga un paquete para o teu sistema da páxina de
[versións](https://github.com/sanchezfauste/fauste-audio-inspector/releases) do
proxecto, cando haxa unha versión. Ata entón, podes [compilalo desde o seu
código
fonte](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Cada paquete trae a xanela, a orde `fauste-inspect` e as licenzas. Ningún se pon
como o programa que abre a túa música. Cada ficheiro ten ao lado un `.sha256`.
Para comprobar unha descarga, executa `sha256sum -c <file>.sha256` en Linux ou
`shasum -a 256 -c <file>.sha256` en macOS.

Os programas non están asinados, así que Windows e macOS din que non saben quen
os fixo.

### Linux {#linux}

| Paquete | Instalar | Quitar |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (calquera distribución) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, e execútao | borra o ficheiro |
| Ficheiro comprimido (`.tar.gz`) | extráeo e executa `fauste-audio-inspector` | borra o cartafol |

Para actualizar, instala o paquete novo do mesmo xeito.

- Para ordenadores ARM, elixe os ficheiros con `aarch64`.
- Necesitan un sistema de 2022 ou posterior (glibc 2.35 ou máis nova).
- A través dunha ligazón chamada `fauste-inspect`, o AppImage é a orde.

### Windows {#windows}

Abre o `.msi`. Instálase só para ti e non pide permisos de administrador. Os
teus ficheiros de audio e cartafoles terán entón o programa no seu menú: en
**Abrir con** os ficheiros, e no menú dos cartafoles (en Windows 11, en
**Mostrar máis opcións**).

- **Unha xanela azul di que Windows protexeu o ordenador:** elixe **Máis
  información** e despois **Executar de todos os xeitos**.
- **Windows 11 bloquéao e non ofrece executalo de todos os xeitos:** está
  activado o **Control intelixente de aplicacións**. Non admite excepcións, e
  non deberías desactivalo por un só programa: mira antes de que te protexe
  (**Seguranza de Windows › Control de aplicacións e navegador**).
- **Actualizar:** abre o `.msi` novo. **Quitar:** usa a lista de programas
  instalados.

O ficheiro `.zip` é unha alternativa portátil: extráeo e executa
`fauste-audio-inspector.exe`.

### macOS {#macos}

Abre o `.dmg` e arrastra o programa a **Aplicacións**. A primeira vez, macOS
négase a abrilo:

1. Elixe **Feito** (**Done**), non movelo ao lixo.
2. Vai a **Axustes do Sistema › Privacidade e seguridade**.
3. A carón do seu nome, elixe **Abrir igualmente** e escribe o teu contrasinal.

A orde está dentro do programa: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Para quitalo, move o programa ao
lixo.

## A primeira análise {#the-first-analysis}

1. Abre **Fauste Audio Inspector**.
2. Solta uns ficheiros ou un cartafol enteiro na xanela, ou usa **Engadir
   ficheiros** e **Engadir cartafol**. A análise comeza ao momento.
3. Elixe unha pista da lista para ver o seu resultado, as súas razóns e o seu
   espectrograma.

![A lista de pistas, cada unha co seu resultado](../../images/guide/list.png)

O seguinte: [a xanela](window.md) e [que significa cada resultado](results.md).

## Formatos {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio e DSD (DSF e DSDIFF). Tamén
se len MP3, AAC (M4A), Ogg Vorbis e Opus, para dicir o que son.

Non se admiten: WavPack en modo híbrido ou con máis de dúas canles, Opus con
máis de dúas canles, Monkey's Audio con mostras de coma flotante, nin DSD
comprimido con DST.
