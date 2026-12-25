# Primers passos

## Instal·lació {#install}

Baixa un paquet per al teu sistema de la pàgina de
[versions](https://github.com/sanchezfauste/fauste-audio-inspector/releases) del
projecte, quan hi hagi una versió. Fins aleshores, pots [compilar-lo des del seu
codi
font](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Cada paquet porta la finestra, l'ordre `fauste-inspect` i les llicències. Cap no
es posa com el programa que obre la teva música. Cada fitxer té al costat un
`.sha256`. Per comprovar una baixada, executa `sha256sum -c <file>.sha256` a
Linux o `shasum -a 256 -c <file>.sha256` a macOS.

Els programes no estan signats, així que Windows i macOS diuen que no saben qui
els ha fet.

### Linux {#linux}

| Paquet | Instal·lar | Treure |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (qualsevol distribució) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, i executa'l | esborra el fitxer |
| Fitxer comprimit (`.tar.gz`) | extreu-lo i executa `fauste-audio-inspector` | esborra la carpeta |

Per actualitzar, instal·la el paquet nou de la mateixa manera.

- Per a ordinadors ARM, tria els fitxers amb `aarch64`.
- Necessiten un sistema del 2022 o posterior (glibc 2.35 o més nova).
- A través d'un enllaç anomenat `fauste-inspect`, l'AppImage és l'ordre.

### Windows {#windows}

Obre el `.msi`. S'instal·la només per a tu i no demana permisos d'administrador.
Els teus fitxers d'àudio i carpetes tindran llavors el programa al seu menú: a
**Obre amb** els fitxers, i al menú de les carpetes (a Windows 11, a **Mostra
més opcions**).

- **Una finestra blava diu que Windows ha protegit l'ordinador:** tria **Més
  informació** i després **Executa igualment**.
- **Windows 11 el bloqueja i no ofereix executar-lo igualment:** està activat el
  **Control intel·ligent d'aplicacions**. No admet excepcions, i no l'hauries de
  desactivar per un sol programa: mira abans de què et protegeix (**Seguretat de
  Windows › Control d'aplicacions i navegador**).
- **Actualitzar:** obre el `.msi` nou. **Treure:** fes servir la llista de
  programes instal·lats.

El fitxer `.zip` és una alternativa portàtil: extreu-lo i executa
`fauste-audio-inspector.exe`.

### macOS {#macos}

Obre el `.dmg` i arrossega el programa a **Aplicacions**. La primera vegada,
macOS es nega a obrir-lo:

1. Tria **D'acord** (o **Fet**), no moure'l a la paperera.
2. Ves a **Configuració del Sistema › Privacitat i seguretat**.
3. Al costat del seu nom, tria **Obre igualment** i escriu la teva contrasenya.

L'ordre és dins del programa: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Per treure'l, mou el programa a la
paperera.

## La primera anàlisi {#the-first-analysis}

1. Obre **Fauste Audio Inspector**.
2. Deixa anar uns fitxers o una carpeta sencera a la finestra, o fes servir
   **Afegeix fitxers** i **Afegeix una carpeta**. L'anàlisi comença de seguida.
3. Tria una pista de la llista per veure'n el resultat, les raons i
   l'espectrograma.

![La llista de pistes, cadascuna amb el seu resultat](../../images/guide/list.png)

A continuació: [la finestra](window.md) i [què vol dir cada
resultat](results.md).

## Formats {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio i DSD (DSF i DSDIFF). També
es llegeixen MP3, AAC (M4A), Ogg Vorbis i Opus, per dir què són.

No s'admeten: WavPack en mode híbrid o amb més de dos canals, Opus amb més de
dos canals, Monkey's Audio amb mostres de coma flotant, ni DSD comprimit amb
DST.
