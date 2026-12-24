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
| `CorruptPacket` | A decoder error; a frame whose channels are not the stream's; a FLAC frame that repeats an earlier position; a reader error in the middle of the stream; a broken structure with nothing else to show for it |
| `Truncated` | A lossless stream that ends before its declared length |
| `Incomplete` | A lossy stream with less audio than the file states, by more than four MP3 frames (0.1 s). Where it is missing is not known |
| `NonFinite` | NaN or infinite samples in a float file: the first one and how many |

At most `MAX_FAULTS` (1000) faults with a position are kept for a file; the rest
are counted. `Truncated`, `Incomplete` and `NonFinite` are always kept.

## What a file states about its length

| Container | Length | Compared |
|---|---|---|
| FLAC, WAV, AIFF, PCM in CAF, ALAC in MP4 | Exact | To the frame |
| ALAC in CAF | May include the padding of the last packet | Within one packet |
| MP3 with a Xing, Info or VBRI frame; AAC in MP4; Ogg | Nearly exact | Within 0.1 s |
| WAV written to a pipe | Not stated | The end of the file is the end of the audio |
| MP3 without such a frame, ADTS | symphonia's estimate | Not used |

## Opening files

- ID3v1 and APEv2 tags after a FLAC are cut off before symphonia sees them:
  it would take them for a part of the last frame and drop both.
- MPEG audio is opened as a stream that cannot seek. Otherwise symphonia
  estimates a missing length and trims the audio to it.
- When a file cannot be opened, or gives no audio, it is tried again as a
  stream that cannot seek. Many readers look at the end first, which an
  interrupted download lacks. Such a file always has a fault.
- A FLAC with neither length nor MD5 may be a cut from a longer stream, so
  its first frame counts as the start.

## Known limits

- Stereo FLAC of 32 bits is refused with its own error: symphonia cannot read
  its 33-bit side channel.
- Other bytes after a FLAC, neither tags nor zeros, make its last frame
  unreadable, and the file is reported as damaged. The reference tool reports
  an error for them too.
- Some valid FLAC files whose header states block sizes in an unusual way
  cannot be opened ("it ends too early").
- A FLAC with neither length nor MD5 that was cut inside a frame shows no
  fault.
- A WAV whose header states a length of zero, as an interrupted recorder
  leaves it, reads as empty.
- A CAF that was cut cannot be opened, so it gives an error, not a position.
- There is no checksum in ALAC, WAV, AIFF or CAF: changed samples cannot be
  noticed.
