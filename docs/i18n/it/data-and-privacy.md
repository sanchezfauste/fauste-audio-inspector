# Dati e privacy

Il programma funziona senza rete. Non ha account né telemetria, e non invia mai
nulla. I link, come quello della licenza, si aprono nel tuo browser web.

I tuoi file audio vengono solo letti. Accanto a essi non viene scritto nulla, a
meno che tu non vi salvi un rapporto o un'immagine.

## Che cosa viene conservato {#what-is-kept}

| Che cosa | Contiene |
|---|---|
| Impostazioni | Le tue scelte |
| Elenco | I percorsi di ciò che hai aggiunto |
| Risultati | Le cifre di ogni file, senza il suo nome |
| Log degli ultimi sette giorni | I percorsi dei file che non si sono potuti analizzare |

## Dove {#where}

| Sistema | Impostazioni, elenco e log | Risultati |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Rimuovere il programma lascia queste cartelle. Puoi eliminarle tu.

## Modalità portatile {#portable-mode}

Imposta `FAUSTE_INSPECTOR_HOME` su una cartella, e tutto viene conservato lì:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
