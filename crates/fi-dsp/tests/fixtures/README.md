# Test fixtures

`decoded-mp3.s16le` is part of a synthetic signal after an MP3 encoder at
128 kbps and a decoder, as raw 16-bit mono samples. Made with `ffmpeg` 8.0.1:

```sh
python3 make.py | ffmpeg -f s16le -ar 44100 -ac 1 -i - -c:a libmp3lame -b:a 128k <dir>/a.mp3
ffmpeg -ss 0.3 -i <dir>/a.mp3 -t 0.2 -f s16le decoded-mp3.s16le
```
