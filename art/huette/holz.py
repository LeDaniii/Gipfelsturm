"""Nahtlose Lärchenmaserung, 4 m x 1,4 m. In Blender mit NumPy ausführbar."""
from pathlib import Path
import numpy as np
import struct
import zlib


def make(path: Path):
    size = 1024
    rng = np.random.default_rng(1286)
    y, x = np.indices((size, size)) / size
    k = np.fft.fftfreq(size) * size

    def noise(h, v):
        spectrum = np.fft.rfft2(rng.standard_normal(x.shape))
        spectrum *= np.exp(-0.5 * ((k[None, :size // 2 + 1] / h) ** 2 + (k[:, None] / v) ** 2))
        a = np.fft.irfft2(spectrum)
        return a / a.std()

    grain = noise(3, 10)
    flow = y + grain * 0.003 + noise(1.2, 4) * 0.005
    knot = np.zeros_like(y)
    for i in range(13):
        dx = ((x - rng.random() + 0.5) % 1 - 0.5) * 4
        dy = ((y - rng.random() + 0.5) % 1 - 0.5) * 1.4
        radius = np.sqrt((dx * rng.uniform(.26, .8)) ** 2 + dy ** 2)
        r = rng.uniform(.014, .039)
        flow += dy * np.exp(-0.15 * (radius / r) ** 2) * 1.3
        knot += np.exp(-(radius / r) ** 2) * (.205 + .13 * np.sin(290 * radius))
    spring = np.sin(np.pi * 2 * (flow * 78 + .13 * noise(8, 36)))
    pores = noise(9, 185)
    fiber = noise(32, 390)
    value = (.52 + .044*grain + .07*pores + .045*fiber + .027*noise(4, 33)
             - .126*np.maximum(spring, 0) ** 5 - knot - .28*np.maximum(pores - 2., 0))
    image = np.uint8(np.clip(value, .04, .94) * 255)
    print("Holz: Mittelwert", image.mean()/255, "Standardabweichung", image.std()/255)

    def chunk(tag, data):
        return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data))

    path.write_bytes(b'\x89PNG\r\n\x1a\n' +
                     chunk(b'IHDR', struct.pack('>2I5B', size, size, 8, 0, 0, 0, 0)) +
                     chunk(b'IDAT', zlib.compress(b''.join(b'\0' + row.tobytes() for row in image), 9)) +
                     chunk(b'IEND', b''))
