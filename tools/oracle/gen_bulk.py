"""Generate exact mean and variance data for the bulk summary with Python fractions.Fraction.

Source: Python standard library fractions; locator: missing; read: none.
Each value is an integer divided by a power of two, so it is an exact f64. The mean and the
sample variance (divisor n - 1) are exact fractions; no float is divided.
Each row: n, values as f64 bits in hex (comma list), mean num/den, variance num/den.
"""

import fractions
import hashlib
import pathlib
import struct

ROOT = pathlib.Path(__file__).resolve().parents[2]
GENERATOR = "tools/oracle/gen_bulk.py"
FIXTURE = "tests/fixtures/bulk_summary.tsv"
MANIFEST = "tests/fixtures/MANIFEST"
SEED = 20261225


class Lcg:
    """A fixed 64-bit linear congruential generator, so the data never changes."""

    def __init__(self, seed: int) -> None:
        """Start the sequence at `seed`."""
        self.state = seed

    def below(self, bound: int) -> int:
        """Return a value in 0 .. bound - 1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.state >> 11) % bound


def bits(value: fractions.Fraction) -> str:
    """Return the f64 bits of an exactly representable fraction, in hex."""
    as_float = value.numerator / value.denominator  # exact: small integer over a power of two
    if fractions.Fraction(as_float) != value:
        msg = "value is not an exact f64"
        raise ValueError(msg)
    return f"{struct.unpack('>Q', struct.pack('>d', as_float))[0]:016x}"


def datasets() -> list[list[fractions.Fraction]]:
    """Return fixed and seeded data sets."""
    out = [
        [fractions.Fraction(x) for x in (1, 2, 3)],
        [fractions.Fraction(5)] * 4,
        [fractions.Fraction(-3, 2), fractions.Fraction(7, 4)],
    ]
    rng = Lcg(SEED)
    for n, shift, span in ((5, 0, 100), (10, 3, 2000), (20, 6, 2**20), (33, 10, 2**20),
                           (50, 2, 50), (60, 8, 2**18)):
        out.append([fractions.Fraction(rng.below(2 * span + 1) - span, 2**shift) for _ in range(n)])
    return out


def main() -> None:
    """Write the fixture and its MANIFEST line, keeping the other MANIFEST lines."""
    lines = [f"# generator: {GENERATOR}", f"# seed: {SEED}; generator version: 1",
             "# sample variance, divisor n - 1; exact fractions",
             "n\tvalues\tmean_num\tmean_den\tvar_num\tvar_den"]
    for data in datasets():
        n = len(data)
        total = fractions.Fraction(sum(data, fractions.Fraction(0)))
        mean = fractions.Fraction(total / n)
        squares = sum((x * x for x in data), fractions.Fraction(0))
        var = fractions.Fraction((squares - total * total / n) / (n - 1))
        lines.append("\t".join([str(n), ",".join(bits(x) for x in data), str(mean.numerator),
                                str(mean.denominator), str(var.numerator), str(var.denominator)]))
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
