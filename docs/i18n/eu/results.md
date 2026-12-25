# Zer esan nahi duen emaitza bakoitzak

| Emaitza | Zer esan nahi duen |
|---|---|
| **Zantzurik ez** | Egiaztapenek ez dute ezohiko ezer aurkitu. Ez da ziurtagiri bat: ikusi [beherago](#what-it-cannot-tell). |
| **Susmagarria** | Ezohiko zerbait, errugabeko azalpenak ere badituena. |
| **Galeradun jatorria ia ziurra** | Oso litekeena da audioa MP3, AAC edo Ogg Vorbis batetik igaro izana. Bi motatako zantzuak bat datoz. |
| **Hondatuta** | Audioaren zati bat falta da, edo ez da kodetu zena. |
| **Ebaluatu gabea** | Ezin izan da egiaztatu. Arrazoia ematen da. |

Inoiz ez du esaten zein den fitxategi bat benetakoa ez izateko probabilitatea.
Hori zure bilduman halako fitxategiak zenbateraino diren ohikoak da, eta
programa batek ere ezin du hori jakin. Neurtu duena erakusten du, eta emaitza
berak nola jokatu zuen jatorri ezaguneko grabazioekin.

## Osotasuna {#integrity}

**Osotasunak** fitxategia osorik dagoen esaten du: **Osorik**, **Hondatuta** edo
**Ezin da egiaztatu**. FLAC, WavPack eta Monkey's Audio formatuek bakarrik
gordetzen dute osorik daudela esateko behar dena. Osorik egoteak ez du ezer
esaten audioa nondik datorren.

![Hondatutako pista bat: zer falta den, eta non](../../images/guide/damaged.png)

## Zer begiratzen duen {#what-it-looks-at}

- **Mozketa.** Galeradun formatuek soinurik altuenak baztertu ohi dituzte.
  Bat-batean amaitzen badira, beti maiztasun berean, jaso egiten da. Grabazio
  batzuk nahita iragazten dira horrela; beraz, berez susmagarria baino ez da.
- **Kodekaren lerrokatzea.** Galeradun formatuek soinua bloke laburretan mozten
  dute, eta bakoitza biribiltzen dute. Horrek arrastoak uzten ditu, baita
  haietatik egindako FLAC batean ere.
- **Itzali eta pizten diren maiztasun altuak**, blokez bloke.
- **Gainlaginketa.** 96 kHz-eko fitxategi baten soinua CD batena amaitzen den
  tokian amaitzen bada, baliteke igo izana. Oraingoz ez da inoiz susmagarria
  baino gehiago.
- **CD batetik egindako DSDa.** DSD fitxategi baten (SACD batekoa) soinua CD
  batena amaitzen den tokian amaitzen bada, ziurrenik CD batekoa bezalako
  audiotik egin zen. Diskoetxe askok egin zuten; beraz, susmagarria baino ez da.
  DSD orok badu berezko zarata, entzuten denaren gainetik.
- **Bit eraginkorrak.** 24 biteko fitxategi baten azken 8 bitak beti zero
  badira, 16 dauzka.

## Zer ezin duen esan {#what-it-cannot-tell}

![Zantzurik gabeko pista bat](../../images/guide/no-indications.png)

**Zantzurik ez** emaitzak esan nahi du ez dela ezer aurkitu, ez aurkitzeko ezer
ez zegoenik.

- **Kalitate handiko galeradun fitxategiak, edo gero laginketa-maiztasuna aldatu
  zaienak**, oharkabean igaro daitezke. Opus ere bai, mozketagatik izan ezik.
- **44,1etik 48 kHz-erako gainlaginketa, edo iragazki leun batekin egindakoa.**
  Probetan ez zen bakar bat ere antzeman.
- **Nork egin zuen.** Diskoetxe batek galeradun master batetik egindako benetako
  edizio bat argitara dezake. Horregatik ez du inoiz esaten fitxategi bat
  faltsua denik.

Artista bakar baten grabazioekin probatu zen: ikusi
[kalibrazioa](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Zer egin fitxategi susmagarri batekin {#what-to-do-with-a-suspicious-file}

- Alderatu beste edizio batekin, edo diskoaren kopia batekin.
- Erosi bazenuen, galdetu dendan nondik datorren masterra.
- Susmagarria laginketa-maiztasuna edo bitak bakarrik badira, fitxategia ez da
  maiztasun txikiagokoa edo bit gutxiagokoa baino okerragoa: leku gehiago
  hartzen du, besterik ez.
- Hondatuta badago, deskargatu edo kopiatu berriro, eta gorde zaharra berria
  egiaztatu arte.

Emaitza bat zantzu bat da, ez froga bat. Ez oinarritu horretan bakarrik pertsona
edo saltzaile bat salatzeko, ezta fitxategi bat ezabatzeko ere.
