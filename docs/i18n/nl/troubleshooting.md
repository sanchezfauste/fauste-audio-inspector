# Problemen oplossen

## Windows of macOS weigert het te openen {#windows-or-macos-refuse-to-open-it}

De programma's zijn niet ondertekend. In [Aan de
slag](getting-started.md#windows) staat wat je kiest.

## Het venster opent niet {#the-window-does-not-open}

Het heeft een grafisch stuurprogramma met OpenGL 2 of nieuwer nodig. Sommige
virtuele machines en externe bureaubladen hebben er geen: gebruik daar [de
opdracht](command-line.md).

## Bestanden slepen doet niets {#dropping-files-does-nothing}

Dat komt voor op Linux-bureaubladen met Wayland en zonder XWayland. Gebruik
**Bestanden toevoegen** en **Map toevoegen**.

## Een bestand is niet beoordeeld {#a-file-is-not-assessed}

De reden staat in de uitleg. Meestal is het stil, te kort, of in een formaat met
verlies, waarbij er geen herkomst met verlies te zoeken valt. Kon het niet
worden geopend, kijk dan welke [formaten](getting-started.md#formats) niet
worden ondersteund.

## Een echte opname is verdacht {#a-genuine-recording-is-suspicious}

Dat kan gebeuren: sommige zijn met opzet steil gefilterd. Lees **Wat kan het nog
meer verklaren?** en vergelijk ze met een andere uitgave. Het is ook de
nuttigste melding die er is: [vertel
ons](https://github.com/sanchezfauste/fauste-audio-inspector/issues) wat het
programma liet zien en hoe je weet waar het bestand vandaan komt. Voeg geen
auteursrechtelijk beschermde audio toe.

## Een bestand is veranderd, maar het resultaat niet {#a-file-has-changed-but-its-result-has-not}

Een resultaat wordt bewaard zolang de grootte en de datum van het bestand gelijk
zijn. Kies **Opnieuw analyseren**.

## Op gehoor vergelijken geeft geen geluid {#comparing-by-ear-has-no-sound}

Het geluid komt uit het apparaat dat je systeem gebruikt. Kies een ander in de
geluidsinstellingen van het systeem, en bereid de passage opnieuw voor.

## Sommige namen verschijnen als vierkantjes {#some-names-are-shown-as-boxes}

Geen enkel lettertype van je systeem heeft die letters. Installeer er een die ze
wel heeft, en open het programma opnieuw. Verder heeft het nergens invloed op.

## Een probleem melden {#reporting-a-problem}

De logbestanden staan in de map `logs`: zie [Gegevens en
privacy](data-and-privacy.md#where). Ze kunnen paden van je bestanden bevatten,
dus bekijk ze voordat je ze deelt.
