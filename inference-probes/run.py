# /// script
# requires-python = ">=3.11"
# ///
"""Run the inference probes with Pyrefly, pyright and TypeScript, and write a score table.

Usage:
    uv run inference-probes/run.py --pyrefly fork=/path/to/pyrefly \
        --pyrefly upstream=/path/to/other/pyrefly [--note TEXT] [--out FILE]

A probe is the block of lines from a `# probe: <name>` marker (`// probe: <name>` in
TypeScript) to the next marker or the end of the file. A tool passes a probe when it
reports no error or warning on those lines, except that every line marked
`# expect-error` must have at least one. TypeScript checks its own `@ts-expect-error`
lines. A probe with no TypeScript block is n/a for TypeScript.
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

PYRIGHT = "pyright@1.1.414"
TYPESCRIPT = "typescript@7.1.2"
PYTHON_VERSION = "3.13"
HERE = Path(__file__).resolve().parent

# File stem -> topic title, in the order the results list them.
TOPICS = {
    "negative": "Narrowing in negative branches",
    "relational": "Facts relating several names",
    "correlated": "Correlated values",
    "enums": "Enums and literals",
    "discriminated": "Discriminated unions",
    "runtime_checks": "`callable`, `hasattr`, `isinstance`",
    "generics": "Generics and literal preservation",
    "shapes": "Dict and list shapes",
    "unannotated": "Unannotated code",
    "traps": "False-positive traps",
}


@dataclass
class Probe:
    name: str
    start: int  # first line, 1-based
    end: int  # last line, inclusive
    expect_error: set[int] = field(default_factory=set)


@dataclass
class Diagnostic:
    file: str  # file name without directory
    line: int  # 1-based
    message: str

    def __post_init__(self) -> None:
        self.message = " ".join(self.message.split())


def parse_probes(path: Path, comment: str) -> tuple[list[Probe], int]:
    """Return the probes in a file and the number of lines before the first probe."""
    lines = path.read_text().splitlines()
    marker = re.compile(rf"^{re.escape(comment)} probe: (\w+)\s*$")
    probes: list[Probe] = []
    for i, text in enumerate(lines, start=1):
        if m := marker.match(text):
            if probes:
                probes[-1].end = i - 1
            probes.append(Probe(m.group(1), i, len(lines)))
        elif probes and text.rstrip().endswith("# expect-error"):
            probes[-1].expect_error.add(i)
    header = probes[0].start - 1 if probes else len(lines)
    return probes, header


def run(cmd: list[str], cwd: Path) -> str:
    """Run a checker at low priority and return its standard output.

    Checkers exit with a nonzero status when they report errors, so the status is
    ignored; an empty output means the tool itself failed.
    """
    proc = subprocess.run(
        ["nice", "-n", "15", *cmd], cwd=cwd, capture_output=True, text=True
    )
    if not proc.stdout.strip():
        sys.exit(f"{' '.join(cmd)} printed nothing:\n{proc.stderr}")
    return proc.stdout


def run_pyrefly(binary: str, workdir: Path, files: list[str]) -> list[Diagnostic]:
    out = run(
        [
            binary,
            "check",
            "--preset",
            "default",
            "--python-version",
            PYTHON_VERSION,
            "--output-format",
            "json",
            *files,
        ],
        workdir,
    )
    return [
        Diagnostic(
            Path(e["path"]).name, e["line"], f"[{e['name']}] {e['concise_description']}"
        )
        for e in json.loads(out)["errors"]
        if e["severity"] in ("error", "warn", "warning")
    ]


def run_pyright(workdir: Path, files: list[str]) -> list[Diagnostic]:
    out = run(
        [
            "uvx",
            "-q",
            PYRIGHT,
            "--outputjson",
            "--pythonversion",
            PYTHON_VERSION,
            *files,
        ],
        workdir,
    )
    return [
        Diagnostic(
            Path(d["file"]).name,
            d["range"]["start"]["line"] + 1,
            f"[{d.get('rule', '')}] {d['message'].splitlines()[0]}",
        )
        for d in json.loads(out)["generalDiagnostics"]
        if d["severity"] in ("error", "warning")
    ]


def run_tsc(workdir: Path, files: list[str]) -> list[Diagnostic]:
    out = (
        run(
            [
                "npx",
                "-y",
                "-p",
                TYPESCRIPT,
                "tsc",
                "--noEmit",
                "--strict",
                "--target",
                "es2022",
                "--lib",
                "es2023",
                "--pretty",
                "false",
                *files,
            ],
            workdir,
        )
        if files
        else ""
    )
    diagnostics = []
    for text in out.splitlines():
        if m := re.match(r"^(.+?)\((\d+),\d+\): error (TS\d+: .*)$", text):
            diagnostics.append(Diagnostic(Path(m[1]).name, int(m[2]), m[3]))
    return diagnostics


def version(cmd: list[str]) -> str:
    proc = subprocess.run(cmd, capture_output=True, text=True)
    return (proc.stdout or proc.stderr).strip().splitlines()[-1]


def score(
    probe: Probe, file: str, diagnostics: list[Diagnostic]
) -> tuple[bool, list[str]]:
    """Score one probe for one tool. Returns whether it passed and why it failed."""
    hits = [
        d for d in diagnostics if d.file == file and probe.start <= d.line <= probe.end
    ]
    problems = [
        f"line {d.line - probe.start + 1}: {d.message}"
        for d in hits
        if d.line not in probe.expect_error
    ]
    for line in sorted(probe.expect_error):
        if not any(d.line == line for d in hits):
            problems.append(
                f"line {line - probe.start + 1}: expected an error, got none"
            )
    return not problems, problems


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--pyrefly",
        action="append",
        default=[],
        metavar="NAME=PATH",
        help="a Pyrefly binary to score, under the column NAME (repeatable)",
    )
    parser.add_argument(
        "--note", action="append", default=[], help="a line for the header"
    )
    parser.add_argument("--out", default=str(HERE / "RESULTS.md"))
    args = parser.parse_args()
    pyreflys = [tuple(p.split("=", 1)) for p in args.pyrefly]

    py_files = [f"{stem}.py" for stem in TOPICS]
    ts_files = sorted(p.name for p in (HERE / "typescript").glob("*.ts"))
    probes = {f: parse_probes(HERE / "python" / f, "#") for f in py_files}
    ts_probes = {f: parse_probes(HERE / "typescript" / f, "//") for f in ts_files}
    ts_where = {p.name: (f, p) for f, (ps, _) in ts_probes.items() for p in ps}

    # Check copies in a temporary folder, so that no configuration file in this
    # repository affects the results.
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        shutil.copytree(HERE / "python", work / "python")
        shutil.copytree(HERE / "typescript", work / "typescript")
        columns: list[tuple[str, list[Diagnostic]]] = []
        for name, binary in pyreflys:
            print(f"running pyrefly ({name})", file=sys.stderr)
            columns.append((name, run_pyrefly(binary, work / "python", py_files)))
        print("running pyright", file=sys.stderr)
        columns.append(("pyright", run_pyright(work / "python", py_files)))
        print("running tsc", file=sys.stderr)
        ts_diagnostics = run_tsc(work / "typescript", ts_files)

    # Diagnostics outside every probe mean a probe file is broken.
    stray = [
        f"{tool}: {d.file}:{d.line}: {d.message}"
        for tool, diags in [*columns, ("TypeScript", ts_diagnostics)]
        for d in diags
        if d.line <= {**probes, **ts_probes}.get(d.file, ([], 0))[1]
    ]

    tools = [name for name, _ in columns] + ["TypeScript"]
    rows = []  # (topic, probe, {tool: "pass" | "fail" | "n/a"})
    failures: dict[str, list[str]] = {t: [] for t in tools}
    for file in py_files:
        topic = TOPICS[file[:-3]]
        for probe in probes[file][0]:
            result = {}
            for tool, diags in columns:
                ok, why = score(probe, file, diags)
                result[tool] = "pass" if ok else "fail"
                if not ok:
                    failures[tool].append(f"`{probe.name}`: " + "; ".join(why))
            if probe.name in ts_where:
                ts_file, ts_probe = ts_where[probe.name]
                ok, why = score(ts_probe, ts_file, ts_diagnostics)
                result["TypeScript"] = "pass" if ok else "fail"
                if not ok:
                    failures["TypeScript"].append(f"`{probe.name}`: " + "; ".join(why))
            else:
                result["TypeScript"] = "n/a"
            rows.append((topic, probe.name, result))
    unknown = set(ts_where) - {name for _, name, _ in rows}
    if unknown:
        sys.exit(f"TypeScript probes with no Python probe: {sorted(unknown)}")

    def tally(selected: list[dict[str, str]], tool: str) -> str:
        scored = [r[tool] for r in selected if r[tool] != "n/a"]
        return f"{scored.count('pass')}/{len(scored)}" if scored else "n/a"

    pyright_version = version(["uvx", "-q", PYRIGHT, "--version"])
    tsc_version = version(["npx", "-y", "-p", TYPESCRIPT, "tsc", "--version"])
    out = [
        "# Inference probe results",
        "",
        "Generated by `inference-probes/run.py`; see README.md for how probes are scored.",
        "",
    ]
    for name, binary in pyreflys:
        out.append(
            f"- {name}: `{version([binary, '--version'])}`, run with `--preset default`."
        )
    out += [
        f"- pyright: `{pyright_version}`, default settings.",
        f"- TypeScript: `tsc` {tsc_version.removeprefix('Version ')}, run with `--strict`.",
        f"- Python version: {PYTHON_VERSION}.",
        *[f"- {note}" for note in args.note],
        "",
        "## Scores by topic",
        "",
        "Each cell is probes passed out of probes scored. n/a probes are not scored.",
        "",
        "| Topic | " + " | ".join(tools) + " |",
        "|---" * (len(tools) + 1) + "|",
    ]
    for topic in TOPICS.values():
        selected = [r for t, _, r in rows if t == topic]
        out.append(
            f"| {topic} | " + " | ".join(tally(selected, t) for t in tools) + " |"
        )
    every = [r for _, _, r in rows]
    out.append(
        "| **Total** | " + " | ".join(f"**{tally(every, t)}**" for t in tools) + " |"
    )
    out += ["", "## Results by probe", ""]
    for topic in TOPICS.values():
        out += [f"### {topic}", "", "| Probe | " + " | ".join(tools) + " |"]
        out.append("|---" * (len(tools) + 1) + "|")
        out += [
            f"| `{name}` | " + " | ".join(r[t] for t in tools) + " |"
            for t_, name, r in rows
            if t_ == topic
        ]
        out.append("")
    out += ["## Why probes failed", ""]
    for tool in tools:
        out += [f"### {tool}", ""]
        out += [f"- {line}" for line in failures[tool]] or ["None."]
        out.append("")
    if stray:
        out += ["## Diagnostics outside probes", ""] + [f"- {s}" for s in stray] + [""]
    Path(args.out).write_text("\n".join(out))
    print(f"wrote {args.out}", file=sys.stderr)


if __name__ == "__main__":
    main()
