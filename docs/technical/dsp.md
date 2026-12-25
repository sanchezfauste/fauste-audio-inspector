# Signal processing (`fi-dsp`)

Pure transforms, without audio files or thresholds. The
[detectors](analysis.md) decide what to do with them.

| Module | What it computes | Used for |
|---|---|---|
| `window.rs` | Windows: Hann for spectra; sine, Vorbis and Kaiser-Bessel-derived, those of the codecs | The transforms below |
| `spectrum.rs` | The power of frames through a Hann window | Cutoff, band holes, upsampling, spectrogram, average spectrum |
| `mdct.rs` | The modified discrete cosine transform, with any window | Codec framing of AAC and Vorbis |
| `mp3.rs` | The analysis filterbank of an MP3 encoder for long blocks: 32 subbands, an 18-line MDCT in each, and the butterflies between neighbours | Codec framing of MP3 |
| `repetition.rs` | How alike a signal and its strongest repetition are, at every lag at once | Leaving out sounds that would pass for framing |
| `dsd.rs` | DSD to PCM at 88.2 or 96 kHz | Everything that is said of DSD: see [Decoding](decoding.md#dsd) |
| `checksum.rs` | CRC-32, with and without zero samples, and the sums of AccurateRip | [Albums](architecture.md#albums) |

## Conventions

- **Scale.** The MDCT and the MP3 filterbank give lines of unit variance for
  white noise of unit variance, so that one threshold means the same in both.
- **Alignment.** The place of the blocks of a codec is not known, so
  `mp3.rs` computes all 576 alignments: the subbands once, without decimation,
  and then the MDCT of each.
- **Sums can be joined.** `crc32_combine` gives the sum of two blocks from that
  of each, which is how the sum of a whole disc comes from its tracks.
