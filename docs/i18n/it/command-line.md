# Il comando

`fauste-inspect` dà gli stessi risultati in un terminale.

```sh
fauste-inspect "My album"          # una cartella con tutto il contenuto, o dei file
fauste-inspect --why song.flac     # la spiegazione completa
fauste-inspect --lang es "Album"   # in spagnolo; di base, la lingua del tuo sistema
fauste-inspect --jobs 2 "Album"    # due file alla volta
```

`--help` elenca le opzioni.

## Negli script {#in-scripts}

| Codice di uscita | Significato |
|---|---|
| 0 | Non è stato trovato nulla, o un file non si è potuto valutare |
| 1 | Un file è sospetto o danneggiato, o il suo audio non è quello che riporta un registro |
| 2 | Un file non si è potuto analizzare, o gli argomenti sono sbagliati |
