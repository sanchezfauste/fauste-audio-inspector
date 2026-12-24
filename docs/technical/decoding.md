# Decoding

`fi-decode` turns a file into exact samples and a list of what went wrong
(spec §3.2). It is built on symphonia. `Decoder` gives blocks; `check_file`
reads a whole file and assesses its integrity.

## Exact samples

- Integer samples are kept left-justified in `i32`: full scale is the same
  at every bit depth and no bit is lost. Float samples stay `f32`, values
  over full scale included.
- Every channel is kept, in file order. Nothing is mixed, resampled or
  dithered.

## Integrity

| Result | When |
|---|---|
| Intact | The MD5 in the file matches the decoded audio, and there is no fault |
| Damaged | The MD5 does not match, or there is any fault |
| Cannot be verified | No fault, and no checksum: formats without one, or a FLAC whose encoder left it out |

A checksum covers the whole stream, so stopping early never counts as a
match.

## Faults

| Fault | Found by |
|---|---|
| `Gap` | A jump in the timestamps of a FLAC. symphonia drops a frame whose CRC is wrong without an error, and the jump is the only sign. Other containers may round their timestamps, so the check is limited to native FLAC |
| `CorruptPacket` | A decoder error; a frame whose channels are not the stream's; a FLAC frame that repeats an earlier position; a reader error in the middle of the stream |
| `Truncated` | A lossless stream that ends before its declared length |
| `NonFinite` | NaN or infinite samples in a float file: the first one and how many |

At most `MAX_FAULTS` (1000) are kept for a file; the rest are counted.

## Known limits

- When a WAV is cut short, the position is the end of the last whole packet:
  up to 1152 frames (26 ms at 44.1 kHz) before the cut.
- symphonia estimates the length of an MP3 that does not state it, and trims
  the audio to the estimate. MPEG audio is therefore opened as a stream that
  cannot seek, which makes it read to the end.
- A missing piece at the end of a lossy file is not detected: those formats
  do not promise an exact length.
