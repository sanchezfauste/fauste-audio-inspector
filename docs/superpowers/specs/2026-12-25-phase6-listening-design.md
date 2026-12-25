# Phase 6: Version 1.1, the listening test and the simulator — Design

Status: written with the recommended options, as the maintainer asked. It
extends the [main design](2026-12-24-fauste-audio-inspector-design.md) §12.

## 1. Why

The program says that a file was very probably made from an MP3. The next
question of a person who cares about sound is **"and would I hear it?"**. Only
their own ears can answer, and only if they do not know what they are listening
to: whoever knows which one is the original hears it better. A blind test
answers with a count, which is evidence as this program understands it.

**Goals**

- Hear a passage of a track against the same passage through an MP3 encoder, at
  the bitrate that one chooses: the *simulator*.
- Hear a track against another of the list: two editions, or the file that is
  suspicious and the rip of the disc.
- Know, by a blind ABX test, whether one tells them apart.

**Anti-goals**

- A music player. There is a passage of some seconds and nothing else.
- Saying that nobody hears it, or that anybody must. The result is of this
  person, this passage and this equipment.
- A result that comes from something else than the sound of the two: a jump in
  level, a click, a delay, an answer given away.

## 2. Approaches

| | What | Cost | Verdict |
|---|---|---|---|
| A | A crate of its own, `fi-listen`: the passage, the encoder, the test as a pure state machine, and an output on `cpal` | An encoder in C (LAME) and ALSA on Linux come into the build | **Chosen** |
| B | Fauste Player's engine | It mixes several players and is made for the air; bound to it | Rejected |
| C | Files for the person to compare with another program | Nobody but an expert would | Rejected |

LAME, because it is what most of the MP3s that go around were made with. An
encoder in Rust without a model of hearing would sound worse than any real MP3
and prove the wrong thing.

## 3. The two sounds

**The passage** is of 20 seconds, or the whole track if it is shorter. The person
chooses where it starts; at first it is in the middle of the track.

**B** is one of:

- the same passage through LAME at 96, 128, 192, 256 or 320 kbps, constant
  bitrate, and decoded again. For tracks at 44.1 or 48 kHz, which is what an MP3
  holds. 128 at first: whoever hears nothing there can stop looking;
- the same passage of another track of the list.

**So that only the sound differs:**

1. *In time.* The delay of the encoder is known, and taken away. Two files are
   lined up by where they resemble each other most, up to two seconds apart. If
   they resemble each other too little (correlation under 0.5), the test is
   refused: "They do not seem to be the same recording." What only one of the two
   holds, at the start or the end, is heard of neither: its silence would tell
   which one it is.
2. *In level.* The louder of two files is turned down to the other (mean power
   of the passage). An MP3 is left as it comes out: its level is part of it.
3. *At the edges.* Both are turned down by the same amount when either would go
   over full scale. Every change of sound goes through 10 ms of silence, also
   when it changes to the same one: the change itself says nothing.
4. *In format.* Mono is heard on both sides. Tracks of more than two channels
   are refused. Both are heard at one rate: the one of A, or the nearest that the
   device takes. What has another is converted, always in the same way, and the
   window says so.

## 4. The test

- 16 rounds. In each, X is A or B by lot, and the person says which. They can
  hear A, B and X as often as they want, and the passage starts again at its
  end. The lots are drawn when the test starts, with the randomness of the
  system.
- Nothing says how it goes until the end. The number of rounds cannot change on
  the way, and a test that is left has no result: whoever stops when they are
  ahead always wins.
- **The result** is a count and what chance gives: "You were right 14 times of
  16. Someone who guesses does as well or better 0.2 % of the time." Then what it
  means:
  - under 1 %: "You tell them apart in this passage, with this equipment."
  - under 5 %: "You probably tell them apart. Another test would make it surer."
  - else: "This does not show that you tell them apart. It does not prove that
    there is nothing to hear, either."
- Nothing is kept or sent.

## 5. Window

**Compare by ear** is an icon next to saving and analysing again. It opens a
dialog with the passage, what to compare with, and **Prepare**. Then:

- **Listen freely**: A and B by their names. This is the simulator.
- **Blind test**: A, B and X; "X is A", "X is B"; "Round 3 of 16".
- Keys: `A`, `B`, `X` to hear them, `Space` to stop.
- A slider for the volume, that starts at half: the passage may be louder than
  what was playing before.

It works while the analysis goes on. Closing the dialog stops the sound.

## 6. Parts

`crates/fi-listen`, without knowledge of the window or of any language:

| Module | What it does |
|---|---|
| `passage` | `Passage { rate, left, right }`: read from a file, resampled |
| `pair` | Lines up, levels and bounds two passages: `Pair` |
| `simulate` | A passage through LAME and back |
| `trial` | The test: rounds, answers, the chance of the result. No sound in it |
| `mix` | What the output asks for, sample by sample: pure, tested without a device |
| `output` | The device, on `cpal`, in a thread of its own |

- The function that the device calls neither allocates nor waits: it reads the
  pair and two atomic numbers.
- Without a device, or when it disappears, the dialog says so and stays.
- Preparing runs outside the thread of the window, and can be cancelled by
  closing.

## 7. Testing

- `trial`: every number of right answers against the binomial distribution; X
  is A about half of the time; an answer changes nothing that can be seen.
- `simulate`: a passage comes back in its place, to the sample, and without what
  an MP3 takes away; the detectors of this program notice it.
- `pair`: a known delay and a known gain are found; two different recordings
  are refused.
- `mix`: no jump greater than the sound has when changing; A, B and X sound the
  same length; it starts again without a click.
- The window, without a device: an output that keeps what it is asked for.

## 8. What is left out

- AAC, Vorbis and Opus in the simulator. One encoder is enough to learn with.
- Choosing the output device: it is the one of the system.
- Bypassing the mixer of the system. It treats both sounds alike.
