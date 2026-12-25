# L'ordre

`fauste-inspect` dona els mateixos resultats en un terminal.

```sh
fauste-inspect "My album"          # una carpeta amb tot el que té, o fitxers
fauste-inspect --why song.flac     # l'explicació completa
fauste-inspect --lang es "Album"   # en castellà; per defecte, l'idioma del teu sistema
fauste-inspect --jobs 2 "Album"    # dos fitxers alhora
```

`--help` enumera les opcions.

## En scripts {#in-scripts}

| Codi de sortida | Significat |
|---|---|
| 0 | No es va trobar res, o un fitxer no es va poder avaluar |
| 1 | Un fitxer és sospitós o està danyat, o el seu àudio no és el que consta en un registre |
| 2 | Un fitxer no es va poder analitzar, o els arguments són incorrectes |
