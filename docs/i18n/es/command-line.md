# La orden

`fauste-inspect` da los mismos resultados en un terminal.

```sh
fauste-inspect "My album"          # una carpeta con todo lo que tiene, o archivos
fauste-inspect --why song.flac     # la explicación completa
fauste-inspect --lang es "Album"   # en español; por defecto, el idioma de tu sistema
fauste-inspect --jobs 2 "Album"    # dos archivos a la vez
```

`--help` enumera las opciones.

## En scripts {#in-scripts}

| Código de salida | Significado |
|---|---|
| 0 | No se encontró nada, o un archivo no se pudo evaluar |
| 1 | Un archivo es sospechoso o está dañado, o su audio no es el que registra un registro |
| 2 | Un archivo no se pudo analizar, o los argumentos son incorrectos |
