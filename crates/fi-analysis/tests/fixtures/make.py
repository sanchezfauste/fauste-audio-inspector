"""Three seconds of synthetic stereo music, as signed 16-bit samples at 44.1 kHz on standard output."""
import math, random, sys
random.seed(7)
rate, out, noise = 44100, bytearray(), [0.0, 0.0]
for i in range(3 * rate):
    t = i / rate
    beat = t % 0.4
    root = [220, 262, 330, 294][int(t / 0.4) % 4]
    tone = sum(math.sin(2 * math.pi * root * k * t) / k for k in range(1, 40)) * math.exp(-4 * beat)
    for c in (0, 1):
        noise[c] = 0.3 * noise[c] + random.gauss(0, 900)
        v = 5000 * tone * (0.6 + 0.4 * c) + noise[c] * (0.3 + math.exp(-12 * beat))
        out += round(max(-32768, min(32767, v))).to_bytes(2, "little", signed=True)
sys.stdout.buffer.write(out)
