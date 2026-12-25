# Der Befehl

`fauste-inspect` liefert dieselben Ergebnisse in einem Terminal.

```sh
fauste-inspect "My album"          # ein Ordner mit allem darin, oder Dateien
fauste-inspect --why song.flac     # die vollständige Erklärung
fauste-inspect --lang es "Album"   # auf Spanisch; standardmäßig die Sprache deines Systems
fauste-inspect --jobs 2 "Album"    # zwei Dateien gleichzeitig
```

`--help` zählt die Optionen auf.

## In Skripten {#in-scripts}

| Exit-Code | Bedeutung |
|---|---|
| 0 | Es wurde nichts gefunden, oder eine Datei ließ sich nicht bewerten |
| 1 | Eine Datei ist verdächtig oder beschädigt, oder ihr Ton ist nicht der, den ein Protokoll aufzeichnet |
| 2 | Eine Datei ließ sich nicht analysieren, oder die Argumente sind falsch |
