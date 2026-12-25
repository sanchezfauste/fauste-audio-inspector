# Polecenie

`fauste-inspect` daje te same wyniki w terminalu.

```sh
fauste-inspect "My album"          # folder z całą zawartością albo pliki
fauste-inspect --why song.flac     # pełne wyjaśnienie
fauste-inspect --lang es "Album"   # po hiszpańsku; domyślnie w języku twojego systemu
fauste-inspect --jobs 2 "Album"    # dwa pliki jednocześnie
```

`--help` wylicza opcje.

## W skryptach {#in-scripts}

| Kod wyjścia | Znaczenie |
|---|---|
| 0 | Nic nie znaleziono albo pliku nie dało się ocenić |
| 1 | Plik jest podejrzany lub uszkodzony albo jego dźwięk nie jest taki, jak zapisano w dzienniku |
| 2 | Pliku nie dało się przeanalizować albo argumenty są błędne |
