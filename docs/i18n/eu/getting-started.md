# Lehen urratsak

## Instalatzea {#install}

Deskargatu zure sistemarako pakete bat proiektuaren
[bertsioen](https://github.com/sanchezfauste/fauste-audio-inspector/releases)
orritik, bertsio bat dagoenean. Ordura arte, [iturburu-kodetik eraiki
dezakezu](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Pakete bakoitzak leihoa, `fauste-inspect` komandoa eta lizentziak dakartza.
Batek ere ez du bere burua zure musika irekitzen duen programa bihurtzen.
Fitxategi bakoitzaren ondoan `.sha256` bat dago. Deskarga bat egiaztatzeko,
exekutatu `sha256sum -c <file>.sha256` Linuxen, edo `shasum -a 256 -c
<file>.sha256` macOSen.

Programak ez daude sinatuta; beraz, Windowsek eta macOSek ez dakitela nork egin
dituen esaten dute.

### Linux {#linux}

| Paketea | Instalatu | Kendu |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (edozein banaketa) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, eta exekutatu | ezabatu fitxategia |
| Artxiboa (`.tar.gz`) | atera eta exekutatu `fauste-audio-inspector` | ezabatu karpeta |

Eguneratzeko, instalatu pakete berria modu berean.

- ARM ordenagailuetarako, aukeratu `aarch64` duten fitxategiak.
- 2022ko edo geroagoko sistema bat behar dute (glibc 2.35 edo berriagoa).
- `fauste-inspect` izeneko esteka baten bidez, AppImage-a komandoa da.

### Windows {#windows}

Ireki `.msi` fitxategia. Zuretzat bakarrik instalatzen da, eta ez du
administratzailerik eskatzen. Zure audio-fitxategiek eta karpetek programa
izango dute menuan: fitxategietan **Ireki honekin** atalean, eta karpeten menuan
(Windows 11n, **Erakutsi aukera gehiago** atalean).

- **Leiho urdin batek dio Windowsek ordenagailua babestu duela:** aukeratu
  **Informazio gehiago** eta gero **Exekutatu halere**.
- **Windows 11k blokeatzen du, eta ez du halere exekutatzeko aukerarik ematen:**
  **Aplikazioen kontrol adimenduna** aktibatuta dago. Ez du salbuespenik
  onartzen, eta ez zenuke programa bakar batengatik desaktibatu behar: begiratu
  lehenik zertatik babesten zaituen (**Windows segurtasuna › Aplikazioen eta
  arakatzailearen kontrola**).
- **Eguneratu:** ireki `.msi` berria. **Kendu:** erabili instalatutako programen
  zerrenda.

`.zip` artxiboa aukera eramangarria da: atera eta exekutatu
`fauste-audio-inspector.exe`.

### macOS {#macos}

Ireki `.dmg` fitxategia eta arrastatu programa **Aplikazioak** karpetara. Lehen
aldian, macOSek ez du ireki nahi izaten:

1. Aukeratu **Eginda** (**Done**), ez zakarrontzira eramatea.
2. Joan **Sistemaren ezarpenak › Pribatutasuna eta segurtasuna** atalera.
3. Izenaren ondoan, aukeratu **Ireki halere** (**Open Anyway**) eta idatzi zure
   pasahitza.

Komandoa programaren barruan dago: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Kentzeko, eraman programa
zakarrontzira.

## Lehen azterketa {#the-first-analysis}

1. Ireki **Fauste Audio Inspector**.
2. Jaregin fitxategi batzuk edo karpeta oso bat leihoan, edo erabili **Gehitu
   fitxategiak** eta **Gehitu karpeta**. Azterketa berehala hasten da.
3. Aukeratu zerrendako pista bat, haren emaitza, arrazoiak eta espektrograma
   ikusteko.

![Pisten zerrenda, bakoitza bere emaitzarekin](../../images/guide/list.png)

Hurrengoa: [leihoa](window.md) eta [zer esan nahi duen emaitza
bakoitzak](results.md).

## Formatuak {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio eta DSD (DSF eta DSDIFF).
MP3, AAC (M4A), Ogg Vorbis eta Opus ere irakurtzen dira, zer diren esateko.

Hauek ez dira onartzen: WavPack modu hibridoan edo bi kanal baino gehiagorekin,
Opus bi kanal baino gehiagorekin, Monkey's Audio koma mugikorreko laginekin, eta
DSTrekin konprimitutako DSD.
