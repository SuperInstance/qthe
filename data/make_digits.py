"""Makes digits.bin: 45 votes trained on small handwritten digits, and 597 digits
that they have not seen. Needs numpy and scikit-learn; nothing else here does.

Bytes: 45 x 65 cells (64 pixels and one that is always for), then for each digit
8 bytes of pixels (lowest bit first, 1 = ink) and one byte that says what it is.
"""
import numpy as np
from sklearn.datasets import load_digits
from sklearn.linear_model import LogisticRegression

x, y = load_digits(return_X_y=True)
ink = x > 7
order = np.random.default_rng(0).permutation(len(y))
learn, test = order[:1200], order[1200:]
out = bytearray()
for a in range(10):
    for b in range(a):
        m = np.isin(y[learn], [a, b])
        voices = np.c_[np.where(ink[learn][m], 1, -1), np.ones(m.sum())]
        w = LogisticRegression(C=0.1, max_iter=2000).fit(voices, y[learn][m] == a).coef_[0]
        w = np.round(w * 63 / np.abs(w).max()).astype(int)
        out += bytes((0 if v == 0 else 64 if v > 0 else 128) | abs(int(v)) for v in w)
for i in test:
    out += np.packbits(ink[i], bitorder="little").tobytes() + bytes([y[i]])
open("digits.bin", "wb").write(out)
print(len(out), "bytes,", len(test), "digits to test")
