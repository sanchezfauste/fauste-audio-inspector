# Primi passi

## Installazione {#install}

Scarica un pacchetto per il tuo sistema dalla pagina delle
[versioni](https://github.com/sanchezfauste/fauste-audio-inspector/releases) del
progetto, quando ci sarà una versione. Fino ad allora puoi [compilarlo dal
codice
sorgente](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Ogni pacchetto porta la finestra, il comando `fauste-inspect` e le licenze.
Nessuno si imposta come programma che apre la tua musica. Accanto a ogni file
c'è un `.sha256`. Per verificare un download, esegui `sha256sum -c
<file>.sha256` su Linux o `shasum -a 256 -c <file>.sha256` su macOS.

I programmi non sono firmati, quindi Windows e macOS dicono di non sapere chi li
ha fatti.

### Linux {#linux}

| Pacchetto | Installare | Rimuovere |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (qualsiasi distribuzione) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, poi eseguilo | elimina il file |
| Archivio (`.tar.gz`) | estrailo ed esegui `fauste-audio-inspector` | elimina la cartella |

Per aggiornare, installa il pacchetto più recente allo stesso modo.

- Per i computer ARM, scegli i file con `aarch64`.
- Serve un sistema del 2022 o successivo (glibc 2.35 o più recente).
- Tramite un collegamento chiamato `fauste-inspect`, l'AppImage è il comando.

### Windows {#windows}

Apri il `.msi`. Si installa solo per te e non chiede permessi di amministratore.
I tuoi file audio e le tue cartelle avranno poi il programma nel loro menu: in
**Apri con** per i file, e nel menu delle cartelle (in Windows 11, in **Mostra
altre opzioni**).

- **Una finestra blu dice che Windows ha protetto il PC:** scegli **Ulteriori
  informazioni** e poi **Esegui comunque**.
- **Windows 11 lo blocca e non offre di eseguirlo comunque:** è attivo **Smart
  App Control**. Non ammette eccezioni, e non dovresti disattivarlo per un solo
  programma: guarda prima da che cosa ti protegge (**Sicurezza di Windows ›
  Controllo delle app e del browser**).
- **Aggiornare:** apri il `.msi` più recente. **Rimuovere:** usa l'elenco dei
  programmi installati.

L'archivio `.zip` è un'alternativa portatile: estrailo ed esegui
`fauste-audio-inspector.exe`.

### macOS {#macos}

Apri il `.dmg` e trascina il programma in **Applicazioni**. La prima volta macOS
si rifiuta di aprirlo:

1. Scegli **Fine**, non di spostarlo nel Cestino.
2. Vai in **Impostazioni di Sistema › Privacy e sicurezza**.
3. Accanto al suo nome scegli **Apri comunque** e inserisci la password.

Il comando è dentro il programma: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Per rimuoverlo, sposta il
programma nel Cestino.

## La prima analisi {#the-first-analysis}

1. Apri **Fauste Audio Inspector**.
2. Trascina dei file o una cartella intera sulla finestra, oppure usa **Aggiungi
   file** e **Aggiungi cartella**. L'analisi parte subito.
3. Scegli una traccia nell'elenco per vedere il suo risultato, le ragioni e il
   suo spettrogramma.

![L'elenco delle tracce, ognuna con il suo risultato](../../images/guide/list.png)

Poi: [la finestra](window.md) e [che cosa significa ogni risultato](results.md).

## Formati {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio e DSD (DSF e DSDIFF).
Vengono letti anche MP3, AAC (M4A), Ogg Vorbis e Opus, per dire che cosa sono.

Non sono supportati: WavPack in modalità ibrida o con più di due canali, Opus
con più di due canali, Monkey's Audio con campioni in virgola mobile e DSD
compresso con DST.
