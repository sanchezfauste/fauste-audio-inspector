# Wat elk resultaat betekent

| Resultaat | Wat het betekent |
|---|---|
| **Geen aanwijzingen** | De controles vonden niets ongewoons. Het is geen certificaat: zie [hieronder](#what-it-cannot-tell). |
| **Verdacht** | Iets ongewoons, dat ook onschuldige verklaringen heeft. |
| **Herkomst met verlies vrijwel zeker** | De audio is zeer waarschijnlijk door een MP3, een AAC of een Ogg Vorbis gegaan. Twee soorten aanwijzingen stemmen overeen. |
| **Beschadigd** | Een deel van de audio ontbreekt, of is niet wat is gecodeerd. |
| **Niet beoordeeld** | Het kon niet worden gecontroleerd. De reden wordt gegeven. |

Het zegt nooit hoe waarschijnlijk het is dat een bestand niet echt is. Dat hangt
af van hoe vaak zulke bestanden in je verzameling voorkomen, en dat kan geen
programma weten. Het toont wat het heeft gemeten, en hoe hetzelfde resultaat het
deed bij opnamen van bekende herkomst.

## Integriteit {#integrity}

De **integriteit** zegt of het bestand heel is: **Intact**, **Beschadigd** of
**Niet te controleren**. Alleen FLAC, WavPack en Monkey's Audio bevatten wat
nodig is om ze intact te noemen. Intact zijn zegt niets over waar de audio
vandaan komt.

![Een beschadigd nummer: wat ontbreekt, en waar](../../images/guide/damaged.png)

## Waar het naar kijkt {#what-it-looks-at}

- **Afsnijding.** Formaten met verlies gooien meestal de hoogste tonen weg. Als
  die abrupt ophouden, altijd bij dezelfde frequentie, wordt dat genoteerd.
  Sommige opnamen zijn met opzet zo gefilterd, dus op zichzelf is het alleen
  verdacht.
- **Uitlijning van de codec.** Formaten met verlies knippen het geluid in korte
  blokken en ronden elk blok af. Dat laat sporen na, zelfs in een FLAC die ervan
  is gemaakt.
- **Hoge frequenties die uit- en aangaan**, blok voor blok.
- **Upsampling.** Een bestand van 96 kHz waarvan het geluid ophoudt waar dat van
  een cd ophoudt, kan zijn verhoogd. Voorlopig is het nooit meer dan verdacht.
- **DSD gemaakt van een cd.** Een DSD-bestand (van een SACD) waarvan het geluid
  ophoudt waar dat van een cd ophoudt, is waarschijnlijk gemaakt van audio zoals
  die van een cd. Veel platenmaatschappijen deden dat, dus het is alleen
  verdacht. Elke DSD heeft eigen ruis boven wat je kunt horen.
- **Effectieve bits.** Een bestand van 24 bits waarvan de laatste 8 bits altijd
  nul zijn, bevat er 16.

## Wat het niet kan zeggen {#what-it-cannot-tell}

![Een nummer zonder aanwijzingen](../../images/guide/no-indications.png)

**Geen aanwijzingen** betekent dat er niets is gevonden, niet dat er niets te
vinden was.

- **Bestanden met verlies van hoge kwaliteit, of waarvan de samplefrequentie
  later is veranderd**, kunnen onopgemerkt blijven. Dat geldt ook voor Opus,
  behalve door de afsnijding.
- **Upsampling van 44,1 naar 48 kHz, of met een zacht filter.** In de tests werd
  er niets van opgemerkt.
- **Wie het heeft gedaan.** Een platenmaatschappij kan een echte uitgave maken
  van een master met verlies. Daarom zegt het nooit dat een bestand vals is.

Het is getest met opnamen van maar één artiest: zie de
[kalibratie](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Wat te doen met een verdacht bestand {#what-to-do-with-a-suspicious-file}

- Vergelijk het met een andere uitgave, of met een kopie van de schijf.
- Als je het hebt gekocht, vraag de winkel waar de master vandaan komt.
- Als alleen de samplefrequentie of de bits verdacht zijn, is het bestand niet
  slechter dan een met de lagere frequentie of met minder bits: het neemt alleen
  meer ruimte in.
- Als het beschadigd is, download of kopieer het opnieuw, en bewaar het oude tot
  je het nieuwe hebt gecontroleerd.

Een resultaat is een aanwijzing, geen bewijs. Ga er niet alleen op af om een
persoon of een verkoper te beschuldigen, of om een bestand te verwijderen.
