# Gegevens en privacy

Het programma werkt zonder netwerk. Het heeft geen accounts en geen telemetrie,
en verstuurt nooit iets. Links, zoals die van de licentie, openen in je
webbrowser.

Je audiobestanden worden alleen gelezen. Er wordt niets naast geschreven, tenzij
je daar een rapport of een afbeelding opslaat.

## Wat wordt bewaard {#what-is-kept}

| Wat | Bevat |
|---|---|
| Instellingen | Je keuzes |
| Lijst | De paden van wat je hebt toegevoegd |
| Resultaten | De cijfers van elk bestand, zonder de naam |
| Logbestand van de laatste zeven dagen | De paden van de bestanden die niet konden worden geanalyseerd |

## Waar {#where}

| Systeem | Instellingen, lijst en logbestanden | Resultaten |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Als je het programma verwijdert, blijven deze mappen staan. Je kunt ze zelf
verwijderen.

## Draagbare modus {#portable-mode}

Stel `FAUSTE_INSPECTOR_HOME` in op een map, en alles wordt daarin bewaard:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
