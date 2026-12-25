# Albums and rip logs

Rips of CDs often come with a log (`.log`, `.accurip`) or a list of checksums
(`.md5`, `.ffp`, `.sfv`). Add the whole folder, and they are compared with the
audio, on your own computer. The result is under the name of the folder, and
explained in **Its album**.

![What is said about an album](../images/guide/album.png)

| Result | What it means |
|---|---|
| **Matches what was recorded** | The audio is exactly that of the rip. |
| **Matches in part** | What could be compared is the same, but there are tracks on one side only, or some could not be read. |
| **Differs from what was recorded** | Some tracks, or all of them, are not. A damaged file gives this, and so do a log copied from another rip, a change of volume, a trimmed silence or another pressing. |
| **Files changed since** | The files are not the same, which editing their tags is enough for. |
| **Nothing to compare** | For example, a log of a CD next to files at 96 kHz, or next to a disc kept as one file. |

A match says that the copy is exact, not that the disc had a good master. A log
can be written by hand, and its signature is not checked.

It also names the tracks whose sound stops suddenly at the end, unless the next
one goes on, and those that are not like the rest: another format, sample rate
or number of bits, or another result about a lossy origin.
