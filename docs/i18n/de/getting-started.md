# Erste Schritte

## Installation {#install}

Lade ein Paket für dein System von der Seite
[Releases](https://github.com/sanchezfauste/fauste-audio-inspector/releases) des
Projekts herunter, sobald es eine Version gibt. Bis dahin kannst du es [aus dem
Quellcode
bauen](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Jedes Paket enthält das Fenster, den Befehl `fauste-inspect` und die Lizenzen.
Keines macht sich zu dem Programm, das deine Musik öffnet. Neben jeder Datei
liegt eine `.sha256`. Um einen Download zu prüfen, führe `sha256sum -c
<file>.sha256` unter Linux oder `shasum -a 256 -c <file>.sha256` unter macOS
aus.

Die Programme sind nicht signiert, daher sagen Windows und macOS, dass sie nicht
wissen, von wem sie stammen.

### Linux {#linux}

| Paket | Installieren | Entfernen |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (jede Distribution) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, dann ausführen | die Datei löschen |
| Archiv (`.tar.gz`) | entpacken und `fauste-audio-inspector` ausführen | den Ordner löschen |

Zum Aktualisieren installierst du das neuere Paket auf dieselbe Weise.

- Wähle für ARM-Computer die Dateien mit `aarch64`.
- Sie brauchen ein System von 2022 oder später (glibc 2.35 oder neuer).
- Über einen Link namens `fauste-inspect` ist das AppImage der Befehl.

### Windows {#windows}

Öffne die `.msi`. Sie installiert nur für dich und verlangt keinen
Administrator. Deine Audiodateien und Ordner haben das Programm dann in ihrem
Menü: bei Dateien unter **Öffnen mit** und im Menü der Ordner (in Windows 11
unter **Weitere Optionen anzeigen**).

- **Ein blaues Fenster sagt, dass der Computer durch Windows geschützt wurde:**
  Wähle **Weitere Informationen** und dann **Trotzdem ausführen**.
- **Windows 11 blockiert es und bietet kein Trotzdem ausführen an:** Die
  **Intelligente App-Steuerung** ist an. Sie kennt keine Ausnahmen, und du
  solltest sie nicht für ein einzelnes Programm ausschalten: Sieh dir zuerst an,
  wovor sie dich schützt (**Windows-Sicherheit › App- & Browsersteuerung**).
- **Aktualisieren:** Öffne die neuere `.msi`. **Entfernen:** Nutze die Liste der
  installierten Programme.

Das Archiv `.zip` ist eine portable Alternative: Entpacke es und führe
`fauste-audio-inspector.exe` aus.

### macOS {#macos}

Öffne die `.dmg` und ziehe das Programm auf **Programme**. Beim ersten Mal
weigert sich macOS, es zu öffnen:

1. Wähle **Fertig**, nicht das Verschieben in den Papierkorb.
2. Gehe zu **Systemeinstellungen › Datenschutz & Sicherheit**.
3. Wähle neben seinem Namen **Dennoch öffnen** und gib dein Passwort ein.

Der Befehl steckt im Programm: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Zum Entfernen verschiebst du das
Programm in den Papierkorb.

## Die erste Analyse {#the-first-analysis}

1. Öffne **Fauste Audio Inspector**.
2. Lege Dateien oder einen ganzen Ordner auf dem Fenster ab, oder nutze
   **Dateien hinzufügen** und **Ordner hinzufügen**. Die Analyse beginnt sofort.
3. Wähle einen Titel in der Liste, um sein Ergebnis, die Gründe dafür und sein
   Spektrogramm zu sehen.

![Die Liste der Titel, jeder mit seinem Ergebnis](../../images/guide/list.png)

Weiter: [das Fenster](window.md) und [was jedes Ergebnis bedeutet](results.md).

## Formate {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio und DSD (DSF und DSDIFF).
MP3, AAC (M4A), Ogg Vorbis und Opus werden ebenfalls gelesen, um zu sagen, was
sie sind.

Nicht unterstützt werden: WavPack im Hybridmodus oder mit mehr als zwei Kanälen,
Opus mit mehr als zwei Kanälen, Monkey's Audio mit Gleitkomma-Samples und mit
DST komprimiertes DSD.
