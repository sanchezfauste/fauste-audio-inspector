# Daten und Datenschutz

Das Programm arbeitet ohne Netzwerk. Es hat keine Konten und keine Telemetrie
und sendet nie etwas. Links, etwa der zur Lizenz, öffnen sich in deinem
Webbrowser.

Deine Audiodateien werden nur gelesen. Neben ihnen wird nichts geschrieben,
außer du speicherst dort einen Bericht oder ein Bild.

## Was gespeichert wird {#what-is-kept}

| Was | Enthält |
|---|---|
| Einstellungen | Deine Auswahl |
| Liste | Die Pfade dessen, was du hinzugefügt hast |
| Ergebnisse | Die Werte jeder Datei, ohne ihren Namen |
| Log der letzten sieben Tage | Die Pfade der Dateien, die sich nicht analysieren ließen |

## Wo {#where}

| System | Einstellungen, Liste und Logs | Ergebnisse |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Beim Entfernen des Programms bleiben diese Ordner. Du kannst sie selbst löschen.

## Portabler Modus {#portable-mode}

Setze `FAUSTE_INSPECTOR_HOME` auf einen Ordner, dann liegt alles darin:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
