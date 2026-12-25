# Aan de slag

## Installeren {#install}

Download een pakket voor je systeem van de pagina
[Releases](https://github.com/sanchezfauste/fauste-audio-inspector/releases) van
het project, zodra er een versie is. Tot die tijd kun je het [vanuit de broncode
bouwen](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Elk pakket bevat het venster, de opdracht `fauste-inspect` en de licenties. Geen
enkel pakket maakt zichzelf het programma dat je muziek opent. Naast elk bestand
staat een `.sha256`. Om een download te controleren, voer je `sha256sum -c
<file>.sha256` uit op Linux of `shasum -a 256 -c <file>.sha256` op macOS.

De programma's zijn niet ondertekend, dus Windows en macOS zeggen dat ze niet
weten wie ze heeft gemaakt.

### Linux {#linux}

| Pakket | Installeren | Verwijderen |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (elke distributie) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, en start het dan | verwijder het bestand |
| Archief (`.tar.gz`) | pak het uit en start `fauste-audio-inspector` | verwijder de map |

Om bij te werken, installeer je het nieuwere pakket op dezelfde manier.

- Kies voor ARM-computers de bestanden met `aarch64`.
- Ze hebben een systeem uit 2022 of later nodig (glibc 2.35 of nieuwer).
- Via een koppeling met de naam `fauste-inspect` is de AppImage de opdracht.

### Windows {#windows}

Open de `.msi`. Die installeert alleen voor jou en vraagt geen beheerder. Je
audiobestanden en mappen hebben het programma dan in hun menu: bij bestanden
onder **Openen met**, en in het menu van een map (in Windows 11 onder **Meer
opties weergeven**).

- **Een blauw venster zegt dat Windows je pc heeft beschermd:** kies **Meer
  informatie** en dan **Toch uitvoeren**.
- **Windows 11 blokkeert het en biedt geen Toch uitvoeren:** **Slim app-beheer**
  staat aan. Het kent geen uitzonderingen, en je zou het niet voor één programma
  moeten uitzetten: kijk eerst waartegen het je beschermt (**Windows-beveiliging
  › App- en browserbeheer**).
- **Bijwerken:** open de nieuwere `.msi`. **Verwijderen:** gebruik de lijst met
  geïnstalleerde programma's.

Het archief `.zip` is een draagbaar alternatief: pak het uit en start
`fauste-audio-inspector.exe`.

### macOS {#macos}

Open de `.dmg` en sleep het programma naar **Programma's**. De eerste keer
weigert macOS het te openen:

1. Kies **Gereed**, niet het verplaatsen naar de prullenmand.
2. Ga naar **Systeeminstellingen › Privacy en beveiliging**.
3. Kies naast de naam **Open toch** en geef je wachtwoord op.

De opdracht zit in het programma: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Om het te verwijderen, verplaats
je het programma naar de prullenmand.

## De eerste analyse {#the-first-analysis}

1. Open **Fauste Audio Inspector**.
2. Sleep een paar bestanden of een hele map naar het venster, of gebruik
   **Bestanden toevoegen** en **Map toevoegen**. De analyse begint meteen.
3. Kies een nummer in de lijst om het resultaat, de redenen ervoor en het
   spectrogram te zien.

![De lijst met nummers, elk met zijn resultaat](../../images/guide/list.png)

Verder: [het venster](window.md) en [wat elk resultaat betekent](results.md).

## Formaten {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio en DSD (DSF en DSDIFF). MP3,
AAC (M4A), Ogg Vorbis en Opus worden ook gelezen, om te zeggen wat ze zijn.

Niet ondersteund worden: WavPack in hybride modus of met meer dan twee kanalen,
Opus met meer dan twee kanalen, Monkey's Audio met drijvendekommasamples, en DSD
dat met DST is gecomprimeerd.
