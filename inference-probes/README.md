# Inference probes

Small programs that test how precisely a checker infers types. Each probe is one
short function (with the classes it needs) in `python/<topic>.py`, and, where
TypeScript has the same construct, a counterpart in `typescript/<topic>.ts`. A
comment on each check gives the ideal type, and the check itself is an
`assert_type` call (`Assert<Equals<...>>` in TypeScript). The results are in
[RESULTS.md](RESULTS.md).

## Running

You need `uv` and `npx` (Node.js). From the repository root:

```sh
cargo build --release
uv run inference-probes/run.py --pyrefly fork=target/release/pyrefly \
    --pyrefly upstream=/path/to/upstream/pyrefly
```

Each `--pyrefly NAME=PATH` adds a column. The script also runs pyright and `tsc` at
the versions pinned at the top of `run.py`, which `uvx` and `npx` download on first
use. Pyrefly runs with `--preset default`, pyright with its default settings and
`tsc` with `--strict`. All three Python checkers target Python 3.13. The script
checks copies of the probes in a temporary folder, so no configuration file applies.
It writes `RESULTS.md`; pass `--out` to write somewhere else.

## Scoring

A probe is the lines from its `# probe: <name>` marker (`// probe: <name>` in
TypeScript) to the next marker. A tool passes the probe when it reports no error or
warning on those lines. A line ending in `# expect-error` must instead get at least
one error: these lines check that the tool still catches a real bug. TypeScript checks
its `// @ts-expect-error` lines itself.

A failed `assert_type` and a false error on correct code both fail a probe. A probe
with no TypeScript counterpart is n/a for TypeScript and is not counted. A
TypeScript counterpart that needs an annotation the Python probe does not have, such
as a parameter type under `--strict`, fails, because TypeScript cannot infer it.

One probe, `gen_const_param`, uses a feature that only the fork has: it imports
`Const` from the fork's `pyrefly_extensions` module, so other Python checkers fail it.

## Adding a probe

Add a marker and a function to the topic file, with an `assert_type` for each fact
you want checked and an `# ideal:` comment. Choose the ideal type from what the
program can do at run time, not from what any checker reports. Add the TypeScript
counterpart under the same name, or explain in the file's top comment why there is
none.
