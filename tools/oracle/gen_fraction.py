"""Generate to_float test data for Fraction with Python fractions.Fraction (exact integers).

Source: Python standard library fractions; locator: missing; read: none.
The rounding is done with integer arithmetic: nearest, ties to even; no float is divided.
Each row: type, numerator, denominator, expected bits in hex or "none".
"""

import fractions
import hashlib
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
GENERATOR = "tools/oracle/gen_fraction.py"
FIXTURE = "tests/fixtures/fraction_to_float.tsv"
MANIFEST = "tests/fixtures/MANIFEST"
SEED = 20261225
IMAX = 2**127 - 1
IMIN = -(2**127)
# (precision bits, exponent bits, hex digits)
FORMATS = {"f32": (24, 8, 8), "f64": (53, 11, 16)}


def encode(value: fractions.Fraction, kind: str) -> str:
    """Bits of the correctly rounded normal float, or "none" outside the normal range."""
    p, eb, digits = FORMATS[kind]
    bias = 2 ** (eb - 1) - 1
    if value == 0:
        return "0" * digits
    magnitude = abs(value)
    e = magnitude.numerator.bit_length() - magnitude.denominator.bit_length()
    if magnitude < fractions.Fraction(2) ** e:
        e -= 1
    if e < 1 - bias:
        return "none"
    scaled = round(magnitude / fractions.Fraction(2) ** (e - p + 1))  # half to even
    if scaled == 2**p:
        scaled //= 2
        e += 1
    if e > bias:
        return "none"
    sign = 1 if value < 0 else 0
    bits = (sign << (p - 1 + eb)) | ((e + bias) << (p - 1)) | (scaled - 2 ** (p - 1))
    return f"{bits:0{digits}x}"


class Lcg:
    """A fixed 64-bit linear congruential generator, so the data never changes."""

    def __init__(self, seed: int) -> None:
        """Start the sequence at `seed`."""
        self.state = seed

    def below(self, bound: int) -> int:
        """Return a value in 0 .. bound - 1, built from 192 bits of the sequence."""
        value = 0
        for _ in range(3):
            self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
            value = (value << 64) | self.state
        return value % bound


def cases() -> list[tuple[int, int]]:
    """Deterministic cases: ties, boundaries, both range ends and seeded random values."""
    out = [(0, 1), (1, 1), (-1, 1), (1, 3), (-1, 3), (2, 3), (1, 10), (-22, 7), (IMAX, 1),
           (IMIN, 1), (1, IMAX), (-1, IMAX), (IMAX, IMAX - 1), (IMIN, IMAX)]
    for p in (24, 53):  # exact ties and just above and below a tie
        for k in (1, 3, 5):
            out += [(2**p + k, 1), (-(2**p + k), 1), (2 * (2**p + k) + 1, 2),
                    (2 * (2**p + k) - 1, 2), (2 ** (p + 20) + 2**20 * k, 2**20)]
    # f32 smallest normal is 2**-126: exactly, one part below, one part above.
    out += [(1, 2**126), (1, 2**126 + 1), (-1, 2**126 - 1), (3, 2**127 - 1), (2**30, 2**126)]
    rng = Lcg(SEED)
    for bits in (8, 24, 53, 64, 100, 127):
        for _ in range(12):
            out.append((rng.below(2 ** (bits + 1)) - 2**bits, min(rng.below(2**bits) + 1, IMAX)))
    return out


def main() -> None:
    """Write the fixture and its MANIFEST line, keeping the other MANIFEST lines."""
    lines = [f"# generator: {GENERATOR}", f"# seed: {SEED}; generator version: 1",
             "# rounding: nearest, ties to even; none: outside the normal range",
             "type\tnum\tden\tbits"]
    for kind in FORMATS:
        for n, d in cases():
            g = fractions.Fraction(n, d)
            lines.append(f"{kind}\t{g.numerator}\t{g.denominator}\t{encode(g, kind)}")
    (ROOT / FIXTURE).write_text("\n".join(lines) + "\n", encoding="utf-8")
    entries = {}
    path = ROOT / MANIFEST
    for line in path.read_text(encoding="utf-8").splitlines():
        digest, rows, rel = line.split(" ", 2)
        entries[rel] = (digest, rows)
    for rel, count in ((FIXTURE, str(len(lines) - 4)), (GENERATOR, "-")):
        entries[rel] = (hashlib.sha256((ROOT / rel).read_bytes()).hexdigest(), count)
    path.write_text("".join(f"{d} {c} {r}\n" for r, (d, c) in sorted(entries.items())),
                    encoding="utf-8")


if __name__ == "__main__":
    main()
