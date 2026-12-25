# Data and privacy

The program works without a network. It has no accounts and no telemetry, and it
never sends anything. Links, such as the one of the licence, open in your web
browser.

Your audio files are only read. Nothing is written next to them unless you save
a report or a picture there.

## What is kept

| What | Holds |
|---|---|
| Settings | Your choices |
| List | The paths of what you added |
| Results | The figures of each file, without its name |
| Log of the last seven days | The paths of the files that could not be analysed |

## Where

| System | Settings, list and logs | Results |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Removing the program leaves these folders. You can delete them yourself.

## Portable mode

Set `FAUSTE_INSPECTOR_HOME` to a folder, and everything is kept in it:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
