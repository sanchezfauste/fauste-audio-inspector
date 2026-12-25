# De opdracht

`fauste-inspect` geeft dezelfde resultaten in een terminal.

```sh
fauste-inspect "My album"          # een map met alles erin, of bestanden
fauste-inspect --why song.flac     # de volledige uitleg
fauste-inspect --lang es "Album"   # in het Spaans; standaard de taal van je systeem
fauste-inspect --jobs 2 "Album"    # twee bestanden tegelijk
```

`--help` somt de opties op.

## In scripts {#in-scripts}

| Afsluitcode | Betekenis |
|---|---|
| 0 | Er is niets gevonden, of een bestand kon niet worden beoordeeld |
| 1 | Een bestand is verdacht of beschadigd, of de audio is niet wat een logboek vastlegt |
| 2 | Een bestand kon niet worden geanalyseerd, of de argumenten kloppen niet |
