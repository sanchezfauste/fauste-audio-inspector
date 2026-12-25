# Komandoa

`fauste-inspect` komandoak emaitza berak ematen ditu terminal batean.

```sh
fauste-inspect "My album"          # karpeta bat barruko guztiarekin, edo fitxategiak
fauste-inspect --why song.flac     # azalpen osoa
fauste-inspect --lang es "Album"   # gaztelaniaz; lehenespenez, zure sistemaren hizkuntzan
fauste-inspect --jobs 2 "Album"    # bi fitxategi aldi berean
```

`--help` komandoak aukerak zerrendatzen ditu.

## Scriptetan {#in-scripts}

| Irteera-kodea | Esanahia |
|---|---|
| 0 | Ez da ezer aurkitu, edo fitxategi bat ezin izan da ebaluatu |
| 1 | Fitxategi bat susmagarria da edo hondatuta dago, edo haren audioa ez da erregistro batek jasotzen duena |
| 2 | Fitxategi bat ezin izan da aztertu, edo argumentuak okerrak dira |
