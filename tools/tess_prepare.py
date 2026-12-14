#!/usr/bin/env python3
"""0.2.1's picture step before Tesseract (ReceiptReader.prepare): grey, then contrast 1.6 with the shift
(-0.5 * 1.6 + 0.5) * 255 - 20, held to 0..255. Writes <picture>.tess.png beside each. Usage: tess_prepare.py <picture>..."""
import sys
from PIL import Image

C = 1.6
SHIFT = (-0.5 * C + 0.5) * 255 - 20
for path in sys.argv[1:]:
    img = Image.open(path).convert("L")
    img.point(lambda v: max(0, min(255, round(v * C + SHIFT)))).save(path + ".tess.png")
