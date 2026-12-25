# La commande

`fauste-inspect` donne les mêmes résultats dans un terminal.

```sh
fauste-inspect "My album"          # un dossier avec tout son contenu, ou des fichiers
fauste-inspect --why song.flac     # l'explication complète
fauste-inspect --lang es "Album"   # en espagnol ; par défaut, la langue de votre système
fauste-inspect --jobs 2 "Album"    # deux fichiers en même temps
```

`--help` énumère les options.

## Dans les scripts {#in-scripts}

| Code de sortie | Signification |
|---|---|
| 0 | Rien n'a été trouvé, ou un fichier n'a pas pu être évalué |
| 1 | Un fichier est suspect ou endommagé, ou son contenu audio n'est pas ce que consigne un journal |
| 2 | Un fichier n'a pas pu être analysé, ou les arguments sont erronés |
