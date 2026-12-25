# Dados e privacidade

O programa funciona sem rede. Não tem contas nem telemetria, e nunca envia nada.
As ligações, como a da licença, abrem no seu navegador web.

Os seus ficheiros de áudio só são lidos. Nada é escrito ao lado deles, a não ser
que guarde aí um relatório ou uma imagem.

## O que fica guardado {#what-is-kept}

| O quê | Contém |
|---|---|
| Definições | As suas escolhas |
| Lista | Os caminhos do que adicionou |
| Resultados | Os números de cada ficheiro, sem o seu nome |
| Registo dos últimos sete dias | Os caminhos dos ficheiros que não puderam ser analisados |

## Onde {#where}

| Sistema | Definições, lista e registos | Resultados |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Remover o programa deixa estas pastas. Pode apagá-las.

## Modo portátil {#portable-mode}

Defina `FAUSTE_INSPECTOR_HOME` com uma pasta, e tudo fica guardado nela:

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
