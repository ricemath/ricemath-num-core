"""Generate independent 50-digit values and partials; no dual numbers.

Source: mpmath (called only); locator: missing; read: none.
Analytic partials are standard calculus; a five-point difference verifies them.
"""

import hashlib
import importlib
import operator
import pathlib
import struct
from typing import Any

# The optional oracle dependency is loaded only when this generator runs.
mp = importlib.import_module("mpmath")
# The scalar type belongs to the optional, dynamically loaded package.
type OracleNumber = Any
ROOT = pathlib.Path(__file__).resolve().parents[2]
GENERATOR = "tools/oracle/gen_functions.py"
FIXTURE = "tests/fixtures/functions.tsv"
# Each pair is a mathematical value function and its analytic partials.
FUNCTIONS = {
    "abs": (abs, lambda x: (mp.sign(x),)),
    "sqrt": (mp.sqrt, lambda x: (1 / (2 * mp.sqrt(x)),)),
    "cbrt": (lambda x: mp.sign(x) * mp.root(abs(x), 3),
             lambda x: (1 / (3 * mp.root(abs(x), 3) ** 2),)),
    "exp": (mp.exp, lambda x: (mp.exp(x),)),
    "exp_m1": (mp.expm1, lambda x: (mp.exp(x),)),
    "ln": (mp.log, lambda x: (1 / x,)),
    "ln_1p": (mp.log1p, lambda x: (1 / (1 + x),)),
    "log2": (lambda x: mp.log(x, 2), lambda x: (1 / (x * mp.log(2)),)),
    "log10": (mp.log10, lambda x: (1 / (x * mp.log(10)),)),
    "sin": (mp.sin, lambda x: (mp.cos(x),)),
    "cos": (mp.cos, lambda x: (-mp.sin(x),)),
    "tan": (mp.tan, lambda x: (1 / mp.cos(x) ** 2,)),
    "asin": (mp.asin, lambda x: (1 / mp.sqrt(1 - x * x),)),
    "acos": (mp.acos, lambda x: (-1 / mp.sqrt(1 - x * x),)),
    "atan": (mp.atan, lambda x: (1 / (1 + x * x),)),
    "atan2": (mp.atan2, lambda x, y: (y / (x*x + y*y), -x / (x*x + y*y))),
    "sinh": (mp.sinh, lambda x: (mp.cosh(x),)),
    "cosh": (mp.cosh, lambda x: (mp.sinh(x),)),
    "tanh": (mp.tanh, lambda x: (1 / mp.cosh(x) ** 2,)),
    "asinh": (mp.asinh, lambda x: (1 / mp.sqrt(1 + x*x),)),
    "acosh": (mp.acosh, lambda x: (1 / mp.sqrt(x*x - 1),)),
    "atanh": (mp.atanh, lambda x: (1 / (1 - x*x),)),
    "hypot": (lambda x, y: mp.sqrt(x*x + y*y),
              lambda x, y: (x / mp.sqrt(x*x + y*y), y / mp.sqrt(x*x + y*y))),
    "powf": (mp.power, lambda x, y: (y * mp.power(x, y - 1),)),
    "erf": (mp.erf, lambda x: (2 * mp.exp(-x*x) / mp.sqrt(mp.pi),)),
    "erfc": (mp.erfc, lambda x: (-2 * mp.exp(-x*x) / mp.sqrt(mp.pi),)),
    "add": (operator.add, lambda _x, _y: (mp.mpf(1), mp.mpf(1))),
    "sub": (operator.sub, lambda _x, _y: (mp.mpf(1), mp.mpf(-1))),
    "mul": (operator.mul, lambda x, y: (y, x)),
    "div": (operator.truediv, lambda x, y: (1 / y, -x / (y*y))),
}
SIGNED = ["-20", "-2", "-0.125", "-1e-20", "0", "1e-20", "0.125", "2", "20"]
POSITIVE = ["1e-20", "0.125", "1", "2", "1e20"]
UNIT = ["-0.9999999", "-0.5", "-1e-20", "0", "1e-20", "0.5", "0.9999999"]


# Points on each side of a branch switch of the `libm` routine (reduction or interval change).
SWITCH = {
    "sin": ["0.7853981", "0.7853982", "1.4901161e-8", "1.4901162e-8"],
    "exp_m1": ["0.3465735", "0.3465737", "1.0397207", "1.0397209"],
    "erfc": ["0.84374", "0.84376", "1.24999", "1.25001"],
}


def points(name: str) -> list[tuple[str, ...]]:
    """Deterministic domain coverage; seeds: none (explicit input grid)."""
    if name in {"atan2", "hypot", "add", "sub", "mul", "div"}:
        return [(x, y) for x, y in (("-3", "4"), ("3", "-4"), ("-3", "-4"),
                ("3", "4"), ("1e-15", "2e-15"), ("1e15", "2e15"), ("0", "2"))]
    if name == "powf":
        return [(x, y) for x, y in (("0", "0.9"), ("0.125", "0.9"), ("2", "-2.5"),
                ("2", "3"), ("1e-20", "0.5"), ("1e20", "0.5"), ("-2", "3"))]
    grids = {
        "asin": UNIT, "acos": UNIT, "atanh": UNIT,
        "ln_1p": ["-0.9999999", *SIGNED[2:]],
        "acosh": ["1.0000002", "1.125", "2", "1e20"],
        "sqrt": POSITIVE, "ln": POSITIVE, "log2": POSITIVE, "log10": POSITIVE,
        "erf": ["-4", *UNIT, "4"], "erfc": ["-4", *UNIT, "4"],
        "tanh": ["-10", *UNIT, "10"],
    }
    values = grids.get(name, SIGNED)
    if name in {"sqrt", "cbrt", "ln"}:
        values = [*values, "0"]
    if name == "ln":
        values = [*values, "inf"]
    if name in {"abs", "cbrt", "sin", "cos", "tan", "atan", "asinh"}:
        values = [*values, "-1e20", "1e20"]
    values = [*values, *SWITCH.get(name, [])]
    return [(x,) for x in values]


def rounded(text: str, kind: str) -> OracleNumber:
    """Round inputs to the target binary format before oracle evaluation."""
    value = float(text)
    if kind == "f32":
        value = struct.unpack("f", struct.pack("f", value))[0]
    return mp.mpf(value)


def difference(name: str, args: tuple[OracleNumber, ...], index: int) -> OracleNumber:
    """Five-point central difference; h respects distance to domain boundaries."""
    function = FUNCTIONS[name][0]
    x = args[index]
    scale = abs(x) if x else mp.mpf(1)
    if name in {"cos", "sin", "tan", "cosh", "sinh", "tanh", "exp", "exp_m1",
                "atan", "asinh", "erf", "erfc", "ln_1p", "asin", "acos", "atanh"}:
        scale = max(scale, mp.mpf(1))
    scale = min(scale, abs(1 - abs(x)) or 1)
    if function in (mp.sin, mp.cos, mp.tan):
        scale = min(scale, mp.mpf(1))
    h = scale * mp.mpf("1e-6")

    def at(offset: int) -> OracleNumber:
        shifted = list(args)
        shifted[index] += offset * h
        return function(*shifted)

    return (at(-2) - 8 * at(-1) + 8 * at(1) - at(2)) / (12 * h)


def row(name: str, kind: str, texts: tuple[str, ...]) -> str:
    """Compute value and partials, rejecting disagreement before writing data."""
    args = tuple(rounded(text, kind) for text in texts)
    function, partials = FUNCTIONS[name]
    undefined = ((name in {"abs", "sqrt", "cbrt", "ln", "powf"} and args[0] == 0)
                 or (name == "ln" and mp.isinf(args[0]))
                 or (name == "hypot" and all(x == 0 for x in args)))
    derivatives = (mp.nan,) * (2 if name == "hypot" else 1) if undefined else partials(*args)
    if not undefined:
        for index, derivative in enumerate(derivatives):
            numeric = difference(name, args, index)
            condition = abs(derivative) if derivative else mp.mpf(1)
            if abs(derivative - numeric) > mp.mpf("1e-20") * condition:
                raise ArithmeticError((name, kind, texts, index, derivative, numeric))
    columns = [name, kind, mp.nstr(args[0], 50), mp.nstr(args[1], 50) if len(args) == 2 else "-",
               mp.nstr(function(*args), 50), mp.nstr(derivatives[0], 50),
               mp.nstr(derivatives[1], 50) if len(derivatives) == 2 else "-"]
    return "\t".join(columns)


def main() -> None:
    """Write the fixture and hashes of this source and the generated data."""
    lines = [f"# generator: {GENERATOR}", "# precision: 50 decimal digits; generator version: 1",
             f"# mpmath version: {mp.__version__}; seeds: none (deterministic grid)",
             "# condition scale: abs(partial), or 1 at zero; difference tolerance: 1e-20 * scale",
             "# powf: constant exponent; dy is absent; undefined derivatives: nan",
             "function\ttype\tx\ty\tvalue\tdx\tdy"]
    for name in FUNCTIONS:
        cases = points(name)
        if name == "hypot":
            cases = [*cases, ("0", "0")]
        for kind in ("f32", "f64"):
            lines.extend(row(name, kind, case) for case in cases)
    path = ROOT / FIXTURE
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    manifest = []
    for rel, count in ((FIXTURE, str(len(lines) - 6)), (GENERATOR, "-")):
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        manifest.append(f"{digest} {count} {rel}")
    (path.parent / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
