# Dane i prywatność

Program działa bez sieci. Nie ma kont ani telemetrii i nigdy niczego nie wysyła.
Odnośniki, takie jak ten do licencji, otwierają się w twojej przeglądarce.

Twoje pliki audio są tylko odczytywane. Nic nie jest zapisywane obok nich, chyba
że zapiszesz tam raport lub obraz.

## Co jest przechowywane {#what-is-kept}

| Co | Zawiera |
|---|---|
| Ustawienia | Twoje wybory |
| Lista | Ścieżki tego, co zostało dodane |
| Wyniki | Wartości każdego pliku, bez jego nazwy |
| Log z ostatnich siedmiu dni | Ścieżki plików, których nie dało się przeanalizować |

## Gdzie {#where}

| System | Ustawienia, lista i logi | Wyniki |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Usunięcie programu pozostawia te foldery. Możesz je usunąć samodzielnie.

## Tryb przenośny {#portable-mode}

Ustaw `FAUSTE_INSPECTOR_HOME` na folder, a wszystko będzie w nim przechowywane:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
