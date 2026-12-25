# Datos y privacidad

El programa funciona sin red. No tiene cuentas ni telemetría, y nunca envía
nada. Los enlaces, como el de la licencia, se abren en tu navegador web.

Tus archivos de audio solo se leen. No se escribe nada junto a ellos, salvo que
guardes ahí un informe o una imagen.

## Qué se guarda {#what-is-kept}

| Qué | Contiene |
|---|---|
| Ajustes | Lo que elegiste |
| Lista | Las rutas de lo que añadiste |
| Resultados | Las cifras de cada archivo, sin su nombre |
| Registro de los últimos siete días | Las rutas de los archivos que no se pudieron analizar |

## Dónde {#where}

| Sistema | Ajustes, lista y registros | Resultados |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Quitar el programa deja estas carpetas. Puedes borrarlas tú.

## Modo portátil {#portable-mode}

Pon en `FAUSTE_INSPECTOR_HOME` una carpeta, y todo se guarda en ella:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
