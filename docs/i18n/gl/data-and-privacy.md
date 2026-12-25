# Datos e privacidade

O programa funciona sen rede. Non ten contas nin telemetría, e nunca envía nada.
As ligazóns, como a da licenza, ábrense no teu navegador web.

Os teus ficheiros de audio só se len. Non se escribe nada a carón deles, salvo
que gardes aí un informe ou unha imaxe.

## Que se garda {#what-is-kept}

| Que | Contén |
|---|---|
| Axustes | O que elixiches |
| Lista | As rutas do que engadiches |
| Resultados | As cifras de cada ficheiro, sen o seu nome |
| Rexistro dos últimos sete días | As rutas dos ficheiros que non se puideron analizar |

## Onde {#where}

| Sistema | Axustes, lista e rexistros | Resultados |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Quitar o programa deixa estes cartafoles. Podes borralos ti.

## Modo portátil {#portable-mode}

Pon en `FAUSTE_INSPECTOR_HOME` un cartafol, e todo se garda nel:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
