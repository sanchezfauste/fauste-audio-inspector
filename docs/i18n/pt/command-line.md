# O comando

`fauste-inspect` dá os mesmos resultados num terminal.

```sh
fauste-inspect "My album"          # uma pasta com tudo o que tem, ou ficheiros
fauste-inspect --why song.flac     # a explicação completa
fauste-inspect --lang es "Album"   # em espanhol; por omissão, o idioma do seu sistema
fauste-inspect --jobs 2 "Album"    # dois ficheiros ao mesmo tempo
```

`--help` enumera as opções.

## Em scripts {#in-scripts}

| Código de saída | Significado |
|---|---|
| 0 | Nada foi encontrado, ou um ficheiro não pôde ser avaliado |
| 1 | Um ficheiro é suspeito ou está danificado, ou o seu áudio não é o que consta num registo |
| 2 | Um ficheiro não pôde ser analisado, ou os argumentos estão errados |
