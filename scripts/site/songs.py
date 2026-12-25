#!/usr/bin/env python3
"""Writes the made-up album that the pictures of the guide show.

    songs.py <folder>

Every sound is computed: there is no recording in it. Needs numpy and ffmpeg.
"""

import hashlib
import subprocess
import sys
import wave
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

RATE = 44_100
SECONDS = 36


def song(seed, beat, root, loud):
    """A plucked chord on each beat over noise that is struck, as drums are."""
    dice = np.random.default_rng(seed)
    out = np.zeros((SECONDS * RATE, 2))
    step = int(beat * RATE)
    for count, start in enumerate(range(0, len(out) - step, step // 2)):
        length = min(len(out) - start, 2 * RATE)
        time = np.arange(length) / RATE
        # The arrangement grows and thins out, so that there is a shape to see.
        part = 0.35 + 0.65 * abs(np.sin(np.pi * start / len(out) * 2.5))
        hit = dice.standard_normal((length, 2))
        hit[1:] -= 0.6 * hit[:-1]
        out[start : start + length] += (
            0.10 * part * (1.6 if count % 2 else 1) * hit * np.exp(-time * (45 if count % 4 else 9))[:, None]
        )
        for note in dice.choice([0, 3, 5, 7, 10, 12, 15], 2, replace=False):
            pitch = root * 2 ** (note / 12)
            sides = dice.uniform(0.4, 1, 2)
            for harmonic in range(1, int(20_500 / pitch)):
                # Only for as long as it is heard: the high ones die at once.
                decay = 1.2 + 0.22 * harmonic
                heard = time[: int(9 / decay * RATE)]
                tone = np.sin(2 * np.pi * pitch * harmonic * heard + dice.uniform(0, 6))
                tone *= 0.12 * part / harmonic * np.exp(-heard * decay)
                out[start : start + len(heard)] += tone[:, None] * sides
        if count % 4 == 0:
            out[start : start + length] += (0.5 * part * np.sin(60 * np.exp(-time * 18)) * np.exp(-time * 9))[:, None]
    out *= np.minimum(1, np.arange(len(out))[::-1] / (2 * RATE))[:, None]
    out += 2e-5 * dice.standard_normal(out.shape)
    return np.tanh(out / np.abs(out).max() * loud) * 0.89


def save(path, sound):
    dither = np.random.default_rng(1).triangular(-1, 0, 1, sound.shape)
    with wave.open(str(path), "wb") as file:
        file.setnchannels(2)
        file.setsampwidth(2)
        file.setframerate(RATE)
        samples = np.round(sound * 32_767 + dither).astype("<i2").tobytes()
        file.writeframes(samples)


def ffmpeg(*arguments):
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", *map(str, arguments)], check=True)


def write(folder, made):
    name, shape, lossy = made
    source = folder / f"{name}.wav"
    save(source, song(*shape))
    if lossy:
        through = folder / f"{name}.mp3"
        ffmpeg("-i", source, *lossy, through)
        ffmpeg("-i", through, source)
        through.unlink()
    ffmpeg("-i", source, "-c:a", "flac", folder / f"{name}.flac")
    with wave.open(str(source), "rb") as file:
        sound = file.readframes(file.getnframes())
    source.unlink()
    return f"{name}.flac:{hashlib.md5(sound).hexdigest()}\n"


def main():
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    songs = [
        ("01 - First Light", (1, 0.50, 110, 1.2), None),
        ("02 - Paper Boats", (2, 0.62, 98, 1.0), ["-c:a", "libmp3lame", "-b:a", "192k"]),
        ("03 - North Window", (3, 0.44, 131, 5.0), None),
        ("04 - Slow Tide", (4, 0.80, 82, 0.8), None),
    ]
    with ProcessPoolExecutor(4) as workers:
        sums = list(workers.map(write, [folder] * len(songs), songs))
    # What a rip leaves next to it.
    (folder / "Made-up Album.ffp").write_text("".join(sums), encoding="utf-8")
    # One of them was damaged on its way.
    hurt = folder / "04 - Slow Tide.flac"
    data = bytearray(hurt.read_bytes())
    middle = len(data) // 2
    data[middle : middle + 400] = bytes(400)
    hurt.write_bytes(data)


if __name__ == "__main__":
    main()
