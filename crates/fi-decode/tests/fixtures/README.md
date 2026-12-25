# Test fixtures

Every file holds the same half second of a synthetic stereo signal (four
sines, 44.1 kHz, 22 050 frames), written by `tone.py`. There is no recorded
audio here.

Made with `flac` 1.5.0 and `ffmpeg` 8.0.1:

```sh
python3 tone.py <dir>   # writes <dir>/tone16.wav and <dir>/tone24.wav

flac -8 --no-padding -o tone16.flac <dir>/tone16.wav
flac -8 --no-padding -o tone24.flac <dir>/tone24.wav

ff() { in=$1; shift; ffmpeg -y -bitexact -i "<dir>/$in" "$@"; }
ff tone16.wav -c:a alac -sample_fmt s16p -flags +bitexact alac16.m4a
ff tone16.wav -c:a alac -sample_fmt s16p -flags +bitexact -movflags +faststart index-first.m4a
ff tone24.wav -c:a alac -sample_fmt s32p -flags +bitexact alac24.m4a
ff tone16.wav -c:a pcm_s16be -flags +bitexact tone16.aiff
ff tone24.wav -c:a pcm_s24be -flags +bitexact tone24.aiff
ff tone16.wav -c:a pcm_s16le -flags +bitexact tone16.caf
ff tone16.wav -c:a alac -sample_fmt s16p -flags +bitexact alac16.caf
ff tone16.wav -c:a libmp3lame -b:a 128k cbr.mp3
ff tone16.wav -c:a libmp3lame -q:a 4 -write_xing 0 -id3v2_version 0 vbr-no-length.mp3
ff tone16.wav -c:a aac -b:a 96k tone.m4a
ff tone16.wav -c:a aac -b:a 96k tone.aac
ff tone16.wav -c:a libvorbis -q:a 3 tone.ogg
ffmpeg -y -bitexact -stream_loop 7 -i <dir>/tone16.wav -c:a libvorbis -q:a 0 four-seconds.ogg

ff tone24.wav -c:a pcm_s32le <dir>/tone32.wav   # uses the side channel, 33 bits deep
flac -8 --no-padding -o stereo32.flac <dir>/tone32.wav
```

`tone.opus` was made with `ff tone16.wav -c:a libopus -b:a 128k
-page_duration 100000 tone.opus`. `ape/` has its own README.
