# Fauste Audio Inspector: user guide

It examines your audio files and explains what their sound shows. Your files
are only read, and nothing leaves your computer.

## Installing

The packages are on the
[page of releases](https://github.com/sanchezfauste/fauste-audio-inspector/releases),
once there is one. Each brings the window, the command `fauste-inspect` and the
licences. None makes itself the program that opens your music.

The programs are not signed: a signature costs money every year. So Windows and
macOS say that they do not know who made them. The `.sha256` next to each file
lets you check that what you have is what was published.

- **Windows:** open the `.msi`. If a blue window says that Windows protected your
  computer, choose **More info** and **Run anyway**. It installs for you alone and
  asks for no administrator. Your audio files and folders then have the
  program in their menu: under **Open with** a file, and in the menu of a folder
  (in Windows 11, under **Show more options**).
  If Windows 11 blocks it and offers no **Run anyway**, **Smart App Control** is on.
  It makes no exceptions, and you should not turn it off for one program: look at
  what it protects you from first (**Windows Security › App & browser control**).
- **macOS:** open the `.dmg` and drag the program to **Applications**. The first
  time, macOS refuses to open it: choose **Done**, not to move it to the Trash. Go
  to **System Settings › Privacy & Security**, next to its name choose **Open
  Anyway**, and give your password. The command is inside the program:
  `/Applications/Fauste Audio Inspector.app/Contents/MacOS/fauste-inspect`.
- **Debian, Ubuntu and the like:** `sudo apt install ./` followed by the name of
  the `.deb`.
- **Fedora and the like:** `sudo dnf install ./` followed by the name of the `.rpm`.
- **openSUSE:** `sudo zypper install --allow-unsigned-rpm ./` followed by the name
  of the `.rpm`.
- **Any other Linux from 2022 or later** (with glibc 2.35 or newer): the `.AppImage`
  needs no installing: allow it to run in its properties, and open it. Through a
  link called `fauste-inspect`, it is the command.

The window needs a graphics driver with OpenGL 2 or newer. Some virtual machines
and remote desktops have none: there, use the command.

To remove it, use the list of programs of your system; on macOS, move it to the
Trash. Your settings, your list and the kept results stay in your user folder.

## Using it

Open **Fauste Audio Inspector** and drop files or a whole folder on it. The
analysis starts at once. The list shows each result as it arrives; choose a
track to see its explanation:

- **Why?** lists what was found. **Show** marks it on the spectrogram.
- **Worth a listen** points at moments that may be damage: an instant of complete
  silence, a wave that stays still, or a click. Music does all of that on purpose
  too, so it does not change the result. Most small clicks are not found.
- **How is it mastered?** gives the usual figures and what stands out. See
  [below](#how-it-was-mastered).
- **What else could explain it?** gives the innocent reasons.
- **What can I do?** suggests the next step.
- Underlined words are explained when you point at them, or reach them with Tab.

Removing a track, or clearing the list, only affects the list: your files stay
where they are. To analyse a cancelled file, or one that could not be opened,
add it again. If dropping does nothing, which happens on Linux desktops with
Wayland and without XWayland, use the buttons.

### Finding tracks

The box above the list finds tracks by their name or that of their folder. The
choice below it shows only some: those that **need attention** (damaged, with
an unusual origin, or that do not match the log of their album), those
**worth a listen**, or those **not assessed**.

The list is there again the next time, and what you add to its folders appears
in it. A file whose size and date are the same is not analysed again: its result
is that of the last time it was read. A failing disk can damage a file without
changing either, so use **Analyse again**, the round arrow above a result, to
check it now.

### The spectrogram

It draws the sound: time from left to right, frequency from bottom to top, and
the lighter, the louder. Point at it to read the time, the frequency and the
level.

| To | With the mouse | With the keyboard |
|---|---|---|
| Zoom time | wheel | + and − |
| Zoom frequency | Ctrl and the wheel | Page Up and Page Down |
| Move | drag | arrows |
| See everything | the last button | 0 |

For the keyboard, first go to the spectrogram with Tab or a click. In a file made from an MP3,
the top is often black from one frequency up, like a cut with scissors.

### Loudness and average spectrum

The same place shows two more pictures. **Loudness** draws how loud each moment is
to the ear, with a line for the whole track. **Average spectrum** shows how much
sound there is in the low, middle and high frequencies.

### Saving a result

The disk above a result saves it, to keep it or to show it to somebody:

- **Report of this track**, or **of its album**: a text file with all that the
  window says, also what the result cannot rule out.
- **Picture**: a PNG with the result and the spectrogram of the whole track. If
  the file has changed since it was analysed, analyse it again first.

You choose where. They carry the name of the file or the folder, but not where
it is on your computer. They are always files that end in `.txt` or `.png`, so
no audio can be written over.

### Comparing by ear

The ear next to a track's name answers another question: *would I hear it?*

1. Choose where the passage starts (it lasts 20 seconds) and what to compare
   with: the MP3 of the track itself, at the bitrate you choose, or another
   track of the list, such as another edition of the same recording. The MP3 is
   for tracks at 32, 44.1 or 48 kHz. The other tracks offered are those of about the
   same length (30 seconds apart at most), and they have to start within two
   seconds of each other and run at the same speed.
2. **Prepare.** The two are lined up in time and set to the same level: the
   louder of two seems better, even when it is not.
3. Hear **A** and **B** as often as you want. You go from one to the other at the
   same point of the passage.
4. **Start the blind test.** In each of 16 rounds, X is A or B by lot, and you
   say which. How it goes is only told at the end: whoever stops while ahead
   always wins.

The result says how many you got right, and how often someone who guesses does
as well. 14 of 16 is hardly luck; 9 of 16 is what guessing gives. It is about
you, that passage and your equipment. Not telling them apart does not prove that
there is nothing to hear, and telling them apart does not say which is better.

Keys: `A`, `B` and `X` to hear them, `Space` to stop. It plays on the device that
your system uses, and nothing of the test is kept.

### Settings

The gear changes the language, how many files are analysed at the same time,
the levels that the colours go over, and whether the list is kept. It also
deletes the stored results, which are only a way to save time. All of it is
kept on your computer: the list with the paths of what you added, the results
without any name, and a log of the last seven days with the paths of the files that could not be
analysed. Nothing is ever sent.

### Languages

The window, the command and what they save speak Basque, Catalan, Dutch, English,
French, Galician, German, Italian, Polish, Portuguese and Spanish. They follow the
language of your system unless you choose another. All but English and Spanish
were written by a machine, and no native speaker has read them yet. If a text is
wrong or sounds odd,
[tell us](https://github.com/sanchezfauste/fauste-audio-inspector/issues).

### As a command

```sh
fauste-inspect "My album"          # a folder with everything inside, or files
fauste-inspect --why song.flac     # the full explanation
fauste-inspect --lang es "Album"   # in Spanish; by default, that of your system
```

`--jobs 2` analyses two files at the same time, if you want the computer free
for other things.

## What each result means

| Result | What it means |
|---|---|
| **No indications** | The checks found nothing unusual. It is not a certificate: see below. |
| **Suspicious** | Something unusual, which also has innocent explanations. |
| **Lossy almost certain** | The audio very probably went through an MP3, an AAC or an Ogg Vorbis. Two kinds of evidence agree. |
| **Damaged** | Part of the audio is missing, or is not what was encoded. |
| **Not assessed** | It could not be checked. The reason is given. |

**Integrity** says whether the file is whole: **Intact**, **Damaged** or
**Cannot be verified**. Only FLAC, WavPack and Monkey's Audio hold what is needed to call them intact.
Being intact says nothing about where the audio comes from.

## What it looks at

- **Cutoff.** Lossy formats usually throw away the highest sounds. If they stop
  abruptly, always at the same frequency, it is noted. Some recordings are
  filtered like that on purpose, so on its own it is only suspicious.
- **Codec framing.** Lossy formats cut the sound into short blocks and round
  each of them. That leaves traces, even in a FLAC made from them.
- **High frequencies that switch off and on**, block by block.
- **Upsampling.** A file at 96 kHz whose sound stops where that of a CD does
  may have been raised. It is never more than suspicious for now.
- **DSD made from a CD.** A DSD file (from an SACD) whose sound stops where that of
  a CD does was probably made from audio like that of a CD. Many record labels did
  it, so it is only suspicious. Every DSD has
  noise of its own above what can be heard.
- **Effective bits.** A 24-bit file whose last 8 bits are always zero holds 16.

## How it was mastered

It does not change the result: a genuine record can be loud, and a wide one can come
from an MP3. There is no mark, because which one sounds better is for you to say.

| Figure | What it tells |
|---|---|
| **DR** (dynamic range) | How far the peaks are above the loudest passages. Up to 7 is called low here, 8 to 13 medium, and 14 or more high; the limits are ours. It is worked out like the values published for many albums, and may differ from them by one. |
| **LUFS** (loudness) | How loud it is. Closer to zero is louder: −8 is a very loud record, −20 a quiet one. |
| **LRA** (loudness range) | How much the loudness changes along the track. |
| **dBTP** (true peak) | The highest point of the wave, also between samples. Above 0, some equipment distorts. |

It also says, when it happens, that the peaks are cut flat, that both channels are the
same, that one is silent or much quieter, that they cancel each other, or that the wave
is off centre. A loud master whose peaks were rounded instead of cut is not noticed as
cut. **All the figures** has the rest.

To compare two editions of an album, compare their DR and their loudness. Do not do it
between a vinyl and a CD: the vinyl can give a higher DR even from the same master.

## Rips and their logs

Rips of CDs often come with a log (`.log`, `.accurip`) or a list of checksums
(`.md5`, `.ffp`, `.sfv`). Add the whole folder, and they are compared with the
audio. The result is under the name of the folder, and explained in **Its
album**.

| Result | What it means |
|---|---|
| **Matches what was recorded** | The audio is exactly that of the rip. |
| **Matches in part** | What could be compared is the same, but there are tracks on one side only, or some could not be read. |
| **Differs from what was recorded** | Some tracks, or all of them, are not. A log copied from another rip gives this, and so do a change of volume, a trimmed silence or another pressing. |
| **Files changed since** | The files are not the same, which editing their tags is enough for. |
| **Nothing to compare** | For example, a log of a CD next to files at 96 kHz, or next to a disc kept as one file. |

A match says that the copy is exact, not that the disc had a good master. A log
can be written by hand, and its signature is not checked.

It also names the tracks whose sound stops suddenly at the end, unless the next
one goes on, and those that are not like the rest: another format, sample
rate or number of bits, or another result about a lossy origin.

## What it cannot tell

- **Lossy files of high quality, or whose sample rate was changed later**, may
  go unnoticed. So may Opus, other than by its cutoff.
- **Upsampling from 44.1 to 48 kHz, or made with a gentle filter.** The tests
  missed all of it.
- **Who did it.** A record label can publish a genuine release made from a
  lossy master. That is why it never says that a file is false.
- **How likely it is that yours are not genuine.** It shows what it measured,
  and how genuine recordings did in the [tests](../technical/calibration.md).
  They were all by one artist.

## What to do with a suspicious file

Compare it with another edition, or with a rip of the disc. If you bought it,
ask the shop where its master comes from. If what is suspicious is only its
sample rate or its bits, the file is not worse than one at the lower rate or
with fewer bits: it just takes more space.

If it is damaged, download or copy it again, and keep the old one until you
have checked the new one.

## In scripts

The exit code of `fauste-inspect` is 0 if nothing was found or a file could not be assessed, 1 if a
file is suspicious or damaged or its audio is not what a log records, and 2 if one could not be analysed or the
arguments are wrong.
