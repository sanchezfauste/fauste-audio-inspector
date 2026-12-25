# Données et confidentialité

Le programme fonctionne sans réseau. Il n'a ni comptes ni télémétrie, et
n'envoie jamais rien. Les liens, comme celui de la licence, s'ouvrent dans votre
navigateur web.

Vos fichiers audio sont seulement lus. Rien n'est écrit à côté d'eux, sauf si
vous y enregistrez un rapport ou une image.

## Ce qui est conservé {#what-is-kept}

| Quoi | Contient |
|---|---|
| Réglages | Vos choix |
| Liste | Les chemins de ce que vous avez ajouté |
| Résultats | Les chiffres de chaque fichier, sans son nom |
| Journal des sept derniers jours | Les chemins des fichiers qui n'ont pas pu être analysés |

## Où {#where}

| Système | Réglages, liste et journaux | Résultats |
|---|---|---|
| Linux | `~/.local/share/fausteaudioinspector` | `~/.cache/fausteaudioinspector/results` |
| Windows | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\data` | `%LOCALAPPDATA%\sanchezfauste\Fauste Audio Inspector\cache\results` |
| macOS | `~/Library/Application Support/com.sanchezfauste.Fauste-Audio-Inspector` | `~/Library/Caches/com.sanchezfauste.Fauste-Audio-Inspector/results` |

Supprimer le programme laisse ces dossiers. Vous pouvez les supprimer vous-même.

## Mode portable {#portable-mode}

Donnez un dossier à `FAUSTE_INSPECTOR_HOME`, et tout y est conservé :

```sh
FAUSTE_INSPECTOR_HOME=/media/usb/inspector fauste-audio-inspector
```
