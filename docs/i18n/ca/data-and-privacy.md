# Dades i privadesa

El programa funciona sense xarxa. No té comptes ni telemetria, i mai no envia
res. Els enllaços, com el de la llicència, s'obren al teu navegador web.

Els teus fitxers d'àudio només es llegeixen. No s'escriu res al seu costat, tret
que hi desis un informe o una imatge.

## Què es desa {#what-is-kept}

| Què | Conté |
|---|---|
| Configuració | El que vas triar |
| Llista | Els camins del que vas afegir |
| Resultats | Les xifres de cada fitxer, sense el seu nom |
| Registre dels últims set dies | Els camins dels fitxers que no es van poder analitzar |

## On {#where}

| Sistema | Configuració, llista i registres | Resultats |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Treure el programa deixa aquestes carpetes. Les pots esborrar tu.

## Mode portàtil {#portable-mode}

Posa a `FAUSTE_INSPECTOR_HOME` una carpeta, i tot s'hi desa:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
