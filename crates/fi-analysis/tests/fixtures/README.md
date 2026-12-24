# Test fixtures

`synthetic.mp3` is a synthetic signal at 128 kbps. Made with `ffmpeg` 8.0.1:

```sh
python3 make.py | ffmpeg -bitexact -f s16le -ar 44100 -ac 2 -i - -c:a libmp3lame -b:a 128k synthetic.mp3
```
