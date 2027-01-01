"""Measure PCM from the shipping C interface without consulting its timeline."""
import ctypes as c
import json
import math
import pathlib
import sys
import wave
from array import array

RATE = 24000
engine = c.CDLL(sys.argv[1])
engine.cw_audio.argtypes = [c.c_char_p]
engine.cw_audio.restype = c.POINTER(c.c_float)
engine.cw_audio_len.restype = c.c_uint32
out = pathlib.Path(sys.argv[2])
out.mkdir(exist_ok=True, parents=True)


def render(name, **overrides):
    request = dict(op="audio", text="ET E", wpm=20, effective=20, pitch=600,
                   rate=RATE, seed=713, filter=500, air=False, difficulty=2)
    request.update(overrides)
    pointer = engine.cw_audio(json.dumps(request).encode())
    samples = pointer[:engine.cw_audio_len()]
    assert samples and max(map(abs, samples)) <= 1 and all(map(math.isfinite, samples))
    values = array("h", (round(s * 32767) for s in samples))
    if sys.byteorder != "little":
        values.byteswap()
    with wave.open(str(out / (name + ".wav")), "wb") as wav:
        wav.setparams((1, 2, RATE, 0, "NONE", ""))
        wav.writeframes(values.tobytes())
    return samples


def power(samples):
    return sum(x*x for x in samples) / len(samples)


def spectrum(samples, hz):
    coeff = 2 * math.cos(2 * math.pi * hz / RATE)
    x = y = 0
    for sample in samples:
        x, y = sample + coeff*x - y, x
    return (x*x + y*y - coeff*x*y) / len(samples)**2


def edges(samples):
    ms = RATE // 1000
    floor = max(map(abs, samples))**2 / 20
    active = [power(samples[i:i+ms]) > floor for i in range(0, len(samples), ms)]
    return [i for i, (a, b) in enumerate(zip([False]+active, active+[False])) if a != b]


clean = render("timing")
measured = edges(clean)
assert len(measured) == 6, measured
assert all(abs(x-y) <= 5 for x, y in zip(measured, [0, 60, 240, 420, 840, 900])), measured
tone = clean[6*24:54*24]
peak = max(range(400, 1001), key=lambda hz: spectrum(tone, hz))
assert abs(peak - 600) <= 1, peak
print(f"ET E at 20 WPM: edges {measured} ms, peak {peak} Hz")
sentence = "CQ CQ DE 9V1AB 9V1AB K"
for name, air in (("clean", False), ("on-air", True)):
    data = render(name, text=sentence, air=air, effective=15)
    bins = range(250, 1351, 5)
    frequencies = sorted(bins, key=lambda hz: spectrum(data[:RATE*4], hz), reverse=True)
    print(f"{name}: {len(data)/RATE:.3f} s, peak {max(map(abs,data)):.3f}, "
          f"RMS {math.sqrt(power(data)):.3f}, strongest bins {frequencies[:5]} Hz")
    if not air:
        assert frequencies[0] == 600
        reference = data
    else:
        assert data != reference and power(data) > 1e-6
