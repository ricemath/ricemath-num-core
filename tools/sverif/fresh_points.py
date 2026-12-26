"""Draw fresh oracle points that are not in tests/fixtures/ (SVERIF-2, routes O and X).

Source: mpmath (called only), through the oracle modules of tools/oracle/; locator: missing;
read: none.
Each function gets at most six inputs: inside the main range, near a range end and on both sides
of a regime change. An input that equals a fixture input after rounding to the type is dropped.
With --upstream-src PATH the version of the upstream crate in PATH is recorded; the upstream values
are taken by the tests from a direct libm call, so the column holds "-".
"""

import argparse
import datetime as dt
import importlib.util
import pathlib
import re
import struct
import sys
import types

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests/sverif/generated/fresh_points.tsv"
GENERATOR = "tools/sverif/fresh_points.py"
MAIN = ["-7.3", "-0.37", "0.61", "3.7", "15.5"]
POS = ["0.3", "0.97", "1.03", "7.7", "1234.5"]
UNIT = ["-0.93", "0.07", "0.4999", "0.97", "0.99999"]
CANDIDATES = {
    "sqrt": [*POS, "1e-300"], "ln": POS, "log2": POS, "log10": POS,
    "cbrt": [*MAIN, "-27.5"], "exp": ["-30.3", "-0.4", "0.9", "11.1", "80.2", "88.5"],
    "exp_m1": ["-3.1", "-0.34", "-1e-9", "1e-9", "0.34", "2.9"],
    "ln_1p": ["-0.93", "-0.34", "-1e-9", "1e-9", "0.34", "9.5"],
    "sin": ["1e-9", "0.7853", "0.7854", "1.5707", "1.5709", "105414357.5"],
    "cos": ["1e-9", "0.7853", "0.7854", "1.5707", "1.5709", "105414357.5"],
    "tan": ["1e-9", "0.7853", "0.7854", "1.5707", "1.5709", "105414357.5"],
    "asin": UNIT, "acos": UNIT, "atan": [*MAIN, "1e7"], "atanh": UNIT,
    "sinh": ["-9.9", "-0.4", "0.2", "3.3", "20.5", "80.1"],
    "cosh": ["-9.9", "-0.4", "0.2", "3.3", "20.5", "80.1"],
    "tanh": ["-3.3", "0.2", "0.55", "1.9", "9.1", "19.5"],
    "asinh": [*MAIN, "1e7"], "acosh": ["1.0001", "1.7", "3.3", "50.5", "1e10"],
    "erf": ["-2.2", "0.3", "0.9", "1.7", "5.9"],
    "erfc": ["-2.2", "0.3", "0.84", "1.7", "6.1", "8.1"],
    "abs": MAIN,
}
PAIRS = {
    "atan2": [("1.5", "-2.5"), ("-0.7", "0.3"), ("1e-7", "3.1"), ("2.2", "1e-7"), ("-5.5", "-6.5")],
    "hypot": [("1.5", "-2.5"), ("-0.7", "0.3"), ("1e-7", "3.1"), ("2.2", "1e-7"),
              ("1e150", "2e150")],
    "powf": [("0.6", "2.7"), ("5.5", "-1.3"), ("1.0001", "30000.5"), ("2.5", "0.5"), ("9.5", "3")],
}
REGIME = {
    "sin": ["2.9802322387695312e-08", "1.4901161193847656e-08", "0.7853981633974483"],
    "cos": ["2.9802322387695312e-08", "1.4901161193847656e-08", "0.7853981633974483"],
    "tan": ["2.9802322387695312e-08", "1.4901161193847656e-08", "0.7853981633974483"],
    "exp_m1": ["0.34657359027997264", "1.0397207708399179", "5.551115123125783e-17"],
    "ln_1p": ["3.725290298461914e-09", "1.862645149230957e-09", "0.41421356237309515"],
    "erfc": ["0.84375", "1.25", "2.857142857142857", "6.0", "26.0"],
}
OFFSETS = ["1e-12", "1e-9", "1e-6", "1e-3", "1e-2"]
DUAL_PAIRS = {"mul": [("1.5", "-2.5"), ("-0.7", "0.3"), ("3.1", "7.7")],
              "div": [("1.5", "-2.5"), ("-0.7", "0.3"), ("3.1", "7.7")]}
SUMMARY_ROWS = 1000
FRACTIONS = [(7, 13), (-355, 113), (2**24 + 7, 1), (2**53 + 7, 1), (2 * (2**24 + 7) + 1, 2),
             (2 * (2**53 + 7) + 1, 2), (10**20 + 1, 3), (-(10**25) - 3, 7), (1, 10**30 + 7),
             (12345678901234567, 1000), (-17, 2**100 + 1)]


def load(name: str) -> types.ModuleType:
    """Import an oracle module of tools/oracle/ without changing it."""
    path = ROOT / "tools/oracle" / f"{name}.py"
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ImportError(str(path))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def to_type(text: str, kind: str) -> float:
    """Round a decimal text to the float type."""
    value = float(text)
    if kind == "f64":
        return value
    try:
        return struct.unpack("f", struct.pack("f", value))[0]
    except OverflowError:
        return float("inf")


def fixture_keys() -> tuple[set, set]:
    """Return the inputs of the fixtures, rounded."""
    funcs = set()
    for line in (ROOT / "tests/fixtures/functions.tsv").read_text().splitlines():
        f = line.split("\t")
        if line.startswith("#") or len(f) < 7 or f[0] == "function":
            continue
        funcs.add((f[0], f[1], to_type(f[2], f[1]), None if f[3] == "-" else to_type(f[3], f[1])))
    fracs = set()
    for line in (ROOT / "tests/fixtures/fraction_to_float.tsv").read_text().splitlines():
        f = line.split("\t")
        if not line.startswith("#") and f[0] in ("f32", "f64"):
            fracs.add((f[0], int(f[1]), int(f[2])))
    return funcs, fracs


def upstream_version(path: str | None) -> str:
    """Read the version of the upstream crate in PATH, or none."""
    if not path:
        return "none"
    text = (pathlib.Path(path) / "Cargo.toml").read_text()
    found = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    return found.group(1) if found else "none"


def regime_lines(gf: types.ModuleType) -> list[str]:
    """Rows on both sides of each switch of the libm branches (f64)."""
    mp = gf.mp
    out = []
    for name, thresholds in REGIME.items():
        for threshold in thresholds:
            for sign in ("-", "+"):
                for off in OFFSETS:
                    x = float(threshold) * (1 + float(sign + off))
                    value = gf.FUNCTIONS[name][0](mp.mpf(x))
                    out.append("\t".join([name, "f64", repr(x), "-", mp.nstr(value, 17), "-"]))
    return out


def dual_lines(gf: types.ModuleType) -> list[str]:
    """Rows of the mpmath partial derivatives at the first six inputs of each function."""
    mp = gf.mp
    out = []
    for name in gf.FUNCTIONS:
        cases = [(x, None) for x in CANDIDATES.get(name, [])] + PAIRS.get(name, []) \
            + DUAL_PAIRS.get(name, [])
        for x, y in cases[:6]:
            fx = to_type(x, "f64")
            fy = None if y is None else to_type(y, "f64")
            args_ = (mp.mpf(fx),) if fy is None else (mp.mpf(fx), mp.mpf(fy))
            parts = tuple(gf.FUNCTIONS[name][1](*args_))
            if name == "powf" and len(args_) == 2:
                base, expo = args_
                parts = (*parts, mp.power(base, expo) * mp.log(base))
            out.append("\t".join([
                "dual_" + name, "f64", repr(fx), "-" if fy is None else repr(fy),
                mp.nstr(parts[0], 17), mp.nstr(parts[1], 17) if len(parts) == 2 else "-"]))
    return out


def summary_lines(gf: types.ModuleType) -> list[str]:
    """1000 rows, then the mpmath mean and sample variance (divisor n - 1)."""
    mp = gf.mp
    state = 20261226
    data = []
    for _ in range(SUMMARY_ROWS):
        state = (state * 6364136223846793005 + 1442695040888963407) % 2**64
        unit = (state >> 11) / 2**53
        data.append(unit * 2000 - 1000 + (1e6 if state & 1 else 0.0))
    out = ["\t".join(["summary_row", "f64", repr(v), "-", "-", "-"]) for v in data]
    exact = [mp.mpf(v) for v in data]
    mean = mp.fsum(exact) / len(exact)
    var = mp.fsum((v - mean) ** 2 for v in exact) / (len(exact) - 1)
    out.append("\t".join(["summary_expect", "f64", str(len(data)), "-",
                           mp.nstr(mean, 17), mp.nstr(var, 17)]))
    return out


def main() -> None:
    """Write the tsv."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--upstream-src", default=None)
    args = parser.parse_args()
    gf, gfr = load("gen_functions"), load("gen_fraction")
    mp = gf.mp
    seen, seen_fr = fixture_keys()
    header = (f"# generator: {GENERATOR} {dt.datetime.now(tz=dt.UTC).date().isoformat()} "
              f"mpmath {mp.__version__} upstream {upstream_version(args.upstream_src)}")
    lines = [header,
             "# columns: function, type, x, y, oracle value (17 digits), upstream value or -",
             "function\ttype\tx\ty\tvalue\tupstream"]
    with mp.workdps(50):
        for name in (*CANDIDATES, *PAIRS):
            cases = [(x, None) for x in CANDIDATES.get(name, [])] + PAIRS.get(name, [])
            for kind in ("f32", "f64"):
                kept = 0
                for x, y in cases:
                    fx = to_type(x, kind)
                    fy = None if y is None else to_type(y, kind)
                    if (name, kind, fx, fy) in seen or kept == 6 or fx == float("inf"):
                        continue
                    args_ = (mp.mpf(fx),) if fy is None else (mp.mpf(fx), mp.mpf(fy))
                    value = gf.FUNCTIONS[name][0](*args_)
                    if kind == "f32" and value != 0 and not 1.2e-38 < abs(value) < 3.4e38:
                        continue
                    lines.append("\t".join([name, kind, repr(fx), "-" if fy is None else repr(fy),
                                            mp.nstr(value, 17), "-"]))
                    kept += 1
        for kind in ("f32", "f64"):
            for n, d in FRACTIONS:
                frac = gfr.fractions.Fraction(n, d)
                if (kind, frac.numerator, frac.denominator) in seen_fr:
                    continue
                lines.append("\t".join(["fraction_to_float", kind, str(frac.numerator),
                                        str(frac.denominator), gfr.encode(frac, kind), "-"]))
        lines.extend(regime_lines(gf))
        lines.extend(dual_lines(gf))
        lines.extend(summary_lines(gf))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    sys.stdout.write(f"{len(lines)} lines\n")


if __name__ == "__main__":
    main()
