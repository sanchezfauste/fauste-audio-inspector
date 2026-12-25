# Troubleshooting

## Windows or macOS refuse to open it

The programs are not signed. See [Getting started](getting-started.md#windows)
for what to choose.

## The window does not open

It needs a graphics driver with OpenGL 2 or newer. Some virtual machines and
remote desktops have none: there, use [the command](command-line.md).

## Dropping files does nothing

It happens on Linux desktops with Wayland and without XWayland. Use **Add
files** and **Add folder**.

## A file is not assessed

The reason is in its explanation. The usual ones are that it is silent, too
short, or in a lossy format, where there is no lossy origin to look for. If it
could not be opened, see the [formats](getting-started.md#formats) that are not
supported.

## A genuine recording is suspicious

It can happen: some are filtered steeply on purpose. Read **What else could
explain it?** and compare it with another edition. It is also the most useful
report there is:
[tell us](https://github.com/sanchezfauste/fauste-audio-inspector/issues) what
the program showed and how you know where the file comes from. Do not attach
copyrighted audio.

## A file has changed, but its result has not

A result is kept while the size and the date of the file are the same. Choose
**Analyse again**.

## Comparing by ear has no sound

It plays on the device that your system uses. Choose another one in the sound
settings of the system, and prepare the passage again.

## Some names are shown as boxes

No font of your system has those letters. Install one that does, and open the
program again. Nothing else is affected.

## Reporting a problem

The logs are in the `logs` folder: see
[Data and privacy](data-and-privacy.md#where). They can hold paths of your
files, so look at them before you share them.
