"""A second of synthetic noise and tones, as signed 16-bit mono at 44.1 kHz on standard output."""
import math, random, sys
random.seed(1)
state, out = 0.0, bytearray()
for i in range(44100):
    t = i / 44100
    state = 0.6 * state + random.gauss(0, 600)
    v = state + sum(2500 / k * math.sin(2 * math.pi * 220 * k * t) for k in range(1, 12))
    out += round(max(-32768, min(32767, v))).to_bytes(2, "little", signed=True)
sys.stdout.buffer.write(out)
