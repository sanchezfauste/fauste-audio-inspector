# What each result means

| Result | What it means |
|---|---|
| **No indications** | The checks found nothing unusual. It is not a certificate: see [below](#what-it-cannot-tell). |
| **Suspicious** | Something unusual, which also has innocent explanations. |
| **Lossy almost certain** | The audio very probably went through an MP3, an AAC or an Ogg Vorbis. Two kinds of evidence agree. |
| **Damaged** | Part of the audio is missing, or is not what was encoded. |
| **Not assessed** | It could not be checked. The reason is given. |

It never says how likely it is that a file is not genuine. That depends on how
common such files are in your collection, which no program can know. It shows
what it measured, and how the same result did on recordings of known origin.

## Integrity

**Integrity** says whether the file is whole: **Intact**, **Damaged** or
**Cannot be verified**. Only FLAC, WavPack and Monkey's Audio hold what is
needed to call them intact. Being intact says nothing about where the audio
comes from.

![A damaged track: what is missing, and where](../images/guide/damaged.png)

## What it looks at

- **Cutoff.** Lossy formats usually throw away the highest sounds. If they stop
  abruptly, always at the same frequency, it is noted. Some recordings are
  filtered like that on purpose, so on its own it is only suspicious.
- **Codec framing.** Lossy formats cut the sound into short blocks and round
  each of them. That leaves traces, even in a FLAC made from them.
- **High frequencies that switch off and on**, block by block.
- **Upsampling.** A file at 96 kHz whose sound stops where that of a CD does
  may have been raised. It is never more than suspicious for now.
- **DSD made from a CD.** A DSD file (from an SACD) whose sound stops where
  that of a CD does was probably made from audio like that of a CD. Many record
  labels did it, so it is only suspicious. Every DSD has noise of its own above
  what can be heard.
- **Effective bits.** A 24-bit file whose last 8 bits are always zero holds 16.

## What it cannot tell

![A track without indications](../images/guide/no-indications.png)

**No indications** means that nothing was found, not that there was nothing to
find.

- **Lossy files of high quality, or whose sample rate was changed later**, may
  go unnoticed. So may Opus, other than by its cutoff.
- **Upsampling from 44.1 to 48 kHz, or made with a gentle filter.** The tests
  missed all of it.
- **Who did it.** A record label can publish a genuine release made from a
  lossy master. That is why it never says that a file is false.

It was tested with recordings by one artist only: see the
[calibration](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## What to do with a suspicious file

- Compare it with another edition, or with a rip of the disc.
- If you bought it, ask the shop where its master comes from.
- If what is suspicious is only its sample rate or its bits, the file is not
  worse than one at the lower rate or with fewer bits: it just takes more
  space.
- If it is damaged, download or copy it again, and keep the old one until you
  have checked the new one.

A result is evidence, not proof. Do not rely on it alone to accuse a person or
a seller, or to delete a file.
