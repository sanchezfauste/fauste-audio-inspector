# Datuak eta pribatutasuna

Programak sarerik gabe funtzionatzen du. Ez du konturik ez telemetriarik, eta
inoiz ez du ezer bidaltzen. Estekak, lizentziarena adibidez, zure
web-nabigatzailean irekitzen dira.

Zure audio-fitxategiak irakurri baino ez dira egiten. Ez da ezer idazten haien
ondoan, zuk bertan txosten edo irudi bat gorde ezean.

## Zer gordetzen den {#what-is-kept}

| Zer | Zer daukan |
|---|---|
| Ezarpenak | Aukeratu duzuna |
| Zerrenda | Gehitu duzunaren bide-izenak |
| Emaitzak | Fitxategi bakoitzaren zifrak, izenik gabe |
| Azken zazpi egunetako erregistroa | Aztertu ezin izan diren fitxategien bide-izenak |

## Non {#where}

| Sistema | Ezarpenak, zerrenda eta erregistroak | Emaitzak |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Programa kentzeak karpeta hauek uzten ditu. Zuk zeuk ezaba ditzakezu.

## Modu eramangarria {#portable-mode}

Jarri karpeta bat `FAUSTE_INSPECTOR_HOME` aldagaian, eta dena bertan gordetzen
da:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
