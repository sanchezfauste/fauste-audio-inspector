"""0.5 s of a synthetic stereo signal at 44.1 kHz, as WAV files of 16 and 24 bits."""
import math, sys, wave
out, rate, frames = sys.argv[1], 44100, 22050
for bits in (16, 24):
    full = 2 ** (bits - 1) - 1
    data = bytearray()
    for i in range(frames):
        t = i / rate
        left = 0.4 * math.sin(2 * math.pi * 440 * t) + 0.2 * math.sin(2 * math.pi * 3000 * t)
        right = 0.3 * math.sin(2 * math.pi * 660 * t) + 0.2 * math.sin(2 * math.pi * 5000 * t)
        for v in (left, right):
            data += round(v * full).to_bytes(bits // 8, "little", signed=True)
    with wave.open(f"{out}/tone{bits}.wav", "wb") as w:
        w.setnchannels(2); w.setsampwidth(bits // 8); w.setframerate(rate); w.writeframes(bytes(data))
