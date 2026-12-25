# A orde

`fauste-inspect` dá os mesmos resultados nun terminal.

```sh
fauste-inspect "My album"          # un cartafol con todo o que ten, ou ficheiros
fauste-inspect --why song.flac     # a explicación completa
fauste-inspect --lang es "Album"   # en español; por defecto, o idioma do teu sistema
fauste-inspect --jobs 2 "Album"    # dous ficheiros á vez
```

`--help` enumera as opcións.

## En scripts {#in-scripts}

| Código de saída | Significado |
|---|---|
| 0 | Non se atopou nada, ou un ficheiro non se puido avaliar |
| 1 | Un ficheiro é sospeitoso ou está danado, ou o seu audio non é o que consta nun rexistro |
| 2 | Un ficheiro non se puido analizar, ou os argumentos son incorrectos |
