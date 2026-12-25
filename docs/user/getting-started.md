# Getting started

## Install

Download a package for your system from the project's
[Releases](https://github.com/sanchezfauste/fauste-audio-inspector/releases)
page, once there is a release. Until then, you can
[build it from its source code](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Each package brings the window, the command `fauste-inspect` and the licences.
None makes itself the program that opens your music. Every file has a `.sha256`
next to it. To check a download, run `sha256sum -c <file>.sha256` on Linux, or
`shasum -a 256 -c <file>.sha256` on macOS.

The programs are not signed, so Windows and macOS say that they do not know who
made them.

### Linux

| Package | Install | Remove |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (any distribution) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, then run it | delete the file |
| Archive (`.tar.gz`) | extract it and run `fauste-audio-inspector` | delete the folder |

To update, install the newer package the same way.

- For ARM computers, choose the files with `aarch64`.
- They need a system from 2022 or later (glibc 2.35 or newer).
- Through a link called `fauste-inspect`, the AppImage is the command.

### Windows

Open the `.msi`. It installs for you alone and asks for no administrator. Your
audio files and folders then have the program in their menu: under **Open
with** a file, and in the menu of a folder (in Windows 11, under **Show more
options**).

- **A blue window says that Windows protected your computer:** choose **More
  info** and then **Run anyway**.
- **Windows 11 blocks it and offers no Run anyway:** **Smart App Control** is
  on. It makes no exceptions, and you should not turn it off for one program:
  look at what it protects you from first (**Windows Security › App & browser
  control**).
- **Updating:** open the newer `.msi`. **Removing:** use the list of installed
  programs.

The `.zip` archive is a portable alternative: extract it and run
`fauste-audio-inspector.exe`.

### macOS

Open the `.dmg` and drag the program to **Applications**. The first time, macOS
refuses to open it:

1. Choose **Done**, not to move it to the Trash.
2. Go to **System Settings › Privacy & Security**.
3. Next to its name choose **Open Anyway**, and give your password.

The command is inside the program:
`/Applications/Fauste Audio Inspector.app/Contents/MacOS/fauste-inspect`.
To remove it, move the program to the Trash.

## The first analysis

1. Open **Fauste Audio Inspector**.
2. Drop some files or a whole folder on the window, or use **Add files** and
   **Add folder**. The analysis starts at once.
3. Choose a track in the list to see its result, the reasons for it and its
   spectrogram.

![The list of tracks, each with its result](../images/guide/list.png)

Next: [the window](window.md), and [what each result means](results.md).

## Formats

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio and DSD (DSF and DSDIFF).
MP3, AAC (M4A), Ogg Vorbis and Opus are also read, to say what they are.

These are not supported: WavPack in hybrid mode or with more than two channels,
Opus with more than two channels, Monkey's Audio with floating-point samples,
and DSD compressed with DST.
