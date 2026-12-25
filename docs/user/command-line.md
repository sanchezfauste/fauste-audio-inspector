# The command

`fauste-inspect` gives the same results in a terminal.

```sh
fauste-inspect "My album"          # a folder with everything inside, or files
fauste-inspect --why song.flac     # the full explanation
fauste-inspect --lang es "Album"   # in Spanish; by default, that of your system
fauste-inspect --jobs 2 "Album"    # two files at the same time
```

`--help` lists the options.

## In scripts

| Exit code | Meaning |
|---|---|
| 0 | Nothing was found, or a file could not be assessed |
| 1 | A file is suspicious or damaged, or its audio is not what a log records |
| 2 | A file could not be analysed, or the arguments are wrong |
