# Language server evaluation

The fork was tested as a language server on 2026-12-30, on branch `fix/lsp`. A small Python
client (stdio JSON-RPC) started `pyrefly lsp`, opened files, sent edits and requests, and recorded
responses, timings and stderr. Every check ran against the fork's debug binary and against a debug
binary of upstream commit `9a18e5519`, which the fork is based on.

## What was tested

| Area | Result |
|---|---|
| Hover after relational facts, correlated values, enum, literal and membership narrowing, destructured discriminants | Correct in every case. For example, after `if a and b: ... else: if a:`, hover on `b` shows `Literal[False]` (upstream: `bool`). Inlay hints show the same types. |
| Per-key dict types: hover, inlay hints, completion | Hover and hints display them as `dict[str, int \| str \| None]`. Completion inside `info["` offers the keys `id`, `name`, `parent` (upstream offers none). Inlay hints inserted `dict[str, ...]`, which lost the per-key types; fixed, see below. |
| Call-site return inference | Hover on `r = i2(1)` shows `int`, on `i2(1.5)` `float`. Same-file edits update hover and diagnostics with no stale types: after changing the caller's argument and the callee's body five times, every result matched a fresh check. |
| `pyrefly_extensions` | `from pyrefly_extensions import typeof, Const` gives no import error, and go-to-definition opens the bundled `pyrefly_extensions.pyi`. |
| Folder with no config | The language server already matches the CLI. With no setting, or `typeCheckingMode = "auto"`, unannotated code is inferred, and `1 / 0` is a warning, as in `pyrefly check`. An explicit `typeCheckingMode = "basic"` gives plain `basic`, as intended. The status bar tooltip still described plain `basic`; fixed. |
| Stress: YoutubeDL.py (2,733 lines), django `db/models/query.py` (3,169), rich `console.py` (2,687), each with its project as the workspace | No panics, hangs or server exits. Nine edits each (half-typed attribute access, an `if` with no body, an unclosed call, an unclosed `def`, a type error, revert) and 15 single-character edits sent without waiting. The final diagnostics always matched the final text, and after each revert the diagnostics equaled the initial ones. |

## Bugs found and fixed

1. **Inlay hints and the "Insert inferred type" code action inserted annotations that break code.**
   For a per-key dict type the edit inserted `dict[str, V]`, which gives every key the union of the
   values, so after accepting the hint on `info = make(1, "a")`, `info["id"] + 1` became an error.
   On a probe file, accepting every hint added 18 errors. Upstream inserts the same text, but the
   fork gives per-key types to many more variables (after calls, appends and joins). Hints for
   names narrowed by `hasattr` inserted `HasAttr["foo"]`, which no module defines (upstream does
   too). These hints now show the type but offer no edit. Test:
   `test_unspellable_types_hint_not_insertable` in `pyrefly/lib/test/lsp/inlay_hint.rs`.
2. **The status bar tooltip for a folder with no config said Pyrefly runs the `basic` preset.** It
   now says that Pyrefly reports `basic`'s errors and infers types as `default` does. The VS Code
   `typeCheckingMode` description says the same. The label stays `Basic`. Test:
   `no_nearby_config_yields_basic_label`.

## Latency

Debug builds, median over the nine edits. "Edit" is the time from `didChange` to the
`publishDiagnostics` for that version. Hover is under 2 ms after every edit except the first hover
after an edit in django (about 250 ms for both binaries). Initial hovers have a median of 1 to 5 ms and
a maximum under 25 ms for both.

With no `typeCheckingMode` setting (django and youtube-dl have no Pyrefly config, so the fork infers
as `default` and upstream uses `basic`; rich migrates its mypy config in both):

| File | Open to first diagnostics, fork / upstream | Edit, fork / upstream | 15 fast edits to final diagnostics, fork / upstream |
|---|---|---|---|
| youtube-dl `YoutubeDL.py` | 1.38 s / 0.78 s | 0.46 s / 0.28 s | 1.41 s / 0.84 s |
| django `query.py` | 1.13 s / 0.59 s | 0.30 s / 0.20 s | 1.06 s / 0.81 s |
| rich `console.py` | 0.75 s / 0.69 s | 0.18 s / 0.17 s | 0.73 s / 0.84 s |

With `typeCheckingMode = "default"` for both:

| File | Open to first diagnostics | Edit | 15 fast edits |
|---|---|---|---|
| youtube-dl `YoutubeDL.py` | 1.43 s / 1.22 s | 0.48 s / 0.32 s | 1.45 s / 0.98 s |
| django `query.py` | 1.15 s / 0.96 s | 0.32 s / 0.29 s | 1.08 s / 0.96 s |
| rich `console.py` | 0.82 s / 0.76 s | 0.18 s / 0.17 s | 0.73 s / 0.84 s |

Under the same preset, rechecking YoutubeDL.py after an edit takes 1.5 times as long on the fork;
the other files differ by 10% or less.

## Tests

`cargo test -p pyrefly --lib`: 7,827 passed. `cargo test -p pyrefly --test pyrefly_check_tests`:
4,855 passed, with `test_protocol_overloaded_generic_self_non_conforming_still_rejected` skipped.
That upstream test overflows the stack on the `inference` branch, even with a 64 MB stack, so its
recursion does not end. My changes do not touch type checking, and another agent recorded the
same overflow on 2026-12-29.

## Left

- Rechecking youtube-dl files after an edit is 1.5 times slower than upstream under the same
  preset. Check time belongs to the separate work on check-time performance.
- Hover on the callee of a call (`i2` in `i2(1)`) shows the declared signature
  `def i2(x: Unknown) -> Unknown`, not the call-site result. Upstream also shows declared
  signatures at call sites, even for generic functions. The result is visible on the assigned
  variable.
- An edit in one open file reaches other open files only after a save (`didSave` or a watched-file
  event). This is upstream behavior and is covered by upstream's
  `test_cross_file_invalidation_in_project_mode`.
- Accepting hints can still add errors in ways upstream shares: a hint gives a reassigned variable
  the type of one assignment (`lower: datetime` before `lower = lower.date()`), and `-> None` on an
  unannotated base stub (`def extract(self, url): pass`) turns off the fork's exemption for its
  overrides, so the override becomes a `bad-override` error.
- `def f[T: "Const"](x: T)` (a quoted bound) does not keep literals; the unquoted form and
  `TypeVar("T", bound="Const")` do. PEP 695 bounds are evaluated lazily, so the quotes are never
  needed. This is a checker issue, not a language server one.
- Per-key dict types display as `dict[str, V]` in hover, which does not show which key has which
  type.
