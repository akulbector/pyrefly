# Rough Edges Investigation and Fixes

Branch: `fix/rough-edges` (rebased onto `inference` at `882e139cb`).
Baseline upstream commit: `9a18e5519`.

## 1. Worst-case check time (clause analysis and correlated values)

### Profiling findings

We generated nine worst-case files (`/private/tmp/claude-501/rough-edges/bench/01..09`) stressing
long `if`/`elif` chains (returning and merging) with active 4-test clauses, deeply nested
`and`/`or` expressions, 4-way correlated merges, unused merge correlations, plain 8-tuple
unpackings, many names with chained merges, and clause cascades. Profiling with
`--report-timeline` and macOS `sample` against upstream `9a18e5519` showed five hotspots:

1. **`Clauses::intersection` (`pyrefly/lib/binding/narrow.rs`)**: Iterated all clauses of every
   incoming path and checked every path with `Clause::implies`, recomputing
   `AtomicNarrowOp::value_test_key()` on every pair (`O(P^2 * C^2 * T^2)`). On an 80-branch
   merging `if`/`elif` with 8 active 4-test clauses, this caused a **14x** binding slowdown.
2. **Deep cloning of `Clauses` in `PathFacts`**: Every branch, boolean op, and negation cloned
   `Vec<Clause>` -> `Vec<ClauseTest>` -> AST `Expr`s inside `AtomicNarrowOp`.
3. **Spurious `AtomicNarrowOp::Implied` cascades (`Clauses::implied_narrows`)**: When multiple
   clauses implied the same narrow on a variable, `NarrowOp::and` wrapped them in `NarrowOp::And`,
   which hit the `_ => true` fallback in `may_rule_out` and triggered redundant cascades of
   `Implied` narrows across all clauses. Compatible tests (such as `x == 1` against `x is not None`)
   also unnecessarily marked `maybe_ruled_out`.
4. **Eager `Binding::Correlation` and redundant `Unpacking` work (`scope.rs`, `bindings.rs`,
   `target.rs`)**: Every qualifying merge eagerly inserted and solved `Binding::Correlation` even
   when its names were never narrowed or compared together; tuple/list literals registered unused
   `Unpacking` entries; `unpacked_element_narrows` repeated `has_only_own_writes` and scope-walking
   lookups for every sibling and cloned `NarrowOp` per sibling.
5. **Repeated tuple-union narrowing and subscript synthesis (`alt/narrow.rs`, `alt/operators.rs`)**:
   Sibling `UnpackedElement` narrows re-narrowed the exact same `(source, op)` tuple union once per
   sibling, and `narrowable_for_facet_chain` / `UnpackedElement` / `on_correlated_operands`
   synthesized AST integer slices and ran full `subscript_infer` to index concrete tuples.

### Changes (all existing limits and precision preserved)

- Store immutable `Clause`s behind `Arc<Clause>` with precomputed `u64` hashes on `ClauseTest`,
  track `maybe_ruled_out` as a `u8` bitmask in `ActiveClause`, and wrap `Clauses` in
  `Option<Arc<Vec<ActiveClause>>>` with copy-on-write mutation.
- Short-circuit `Clauses::intersection` on empty paths, pointer-equal `Arc`s, and candidates
  already implied by kept clauses; use `Arc::ptr_eq` and length checks in `Clause::implies`.
- Fix `op_may_rule_out` for `NarrowOp::And`/`Or` and compatible `None`/`bool` tests, and avoid
  cloning `Clauses` in `implied_narrows` unless a `maybe_ruled_out` bit actually changes.
- Materialize `Binding::Correlation` lazily on first use, skip `Unpacking` registration for
  non-starred tuple/list literals, pre-filter `has_only_own_writes` when building `Unpacking`,
  share `UnpackedElementNarrow.op` via `Arc`, and add a fast path in `bind_narrow_ops` when no
  clauses are active.
- Index concrete tuples directly via `concrete_tuple_element` (avoiding subscript AST synthesis),
  cache the narrowed tuple union across consecutively solved `UnpackedElement` siblings in
  `ThreadState`, and short-circuit when the extracted element equals the existing type.

### Before / after timings (unoptimized dev binaries, `--preset default --threads 1`)

| Benchmark | Upstream (s) | Fork before (ratio) | Fork after (ratio) | Bind ratio (before -> after) | Solve ratio (before -> after) |
|---|---:|---:|---:|---:|---:|
| `01_long_if_elif_clauses.py` | 0.938 | 1.374 (1.46x) | 0.896 (0.95x) | 4.75x -> 1.45x | 1.15x -> 1.11x |
| `02_long_if_elif_merging.py` | 1.017 | 3.006 (2.96x) | 1.111 (1.09x) | 14.19x -> 1.61x | 1.67x -> 1.02x |
| `03_deep_and_or.py`* | 4.054 | 5.112 (1.26x) | 4.410 (1.09x) | 2.73x -> 1.62x | 1.04x -> 1.01x |
| `04_merges_4way_correlated.py`* | 3.378 | 3.549 (1.05x) | 3.481 (1.03x) | 1.13x -> 1.09x | 1.04x -> 1.02x |
| `05_merges_unused_corr.py` | 1.405 | 1.429 (1.02x) | 1.447 (1.03x) | 1.05x -> 1.06x | 1.00x -> 1.02x |
| `06_plain_tuple_unpacks.py` | 1.648 | 2.274 (1.38x) | 2.085 (1.27x) | 2.68x -> 1.89x | 1.19x -> 1.19x |
| `07_many_names_clauses_merges.py` | 0.645 | 0.903 (1.40x) | 0.860 (1.33x) | 1.65x -> 1.54x | 1.56x -> 1.44x |
| `08_clause_cascade.py`* | 0.684 | 0.833 (1.22x) | 0.791 (1.16x) | 1.94x -> 1.57x | 1.23x -> 1.13x |
| `09_corr_4way_elif.py`* | 0.522 | 0.537 (1.03x) | 0.539 (1.03x) | 1.16x -> 1.03x | 1.03x -> 1.04x |

\* Measured in the interleaved 3-way run on `pyrefly-opt2`; the remaining five were re-measured on
the final rebased binary (`pyrefly-final`). All benchmarks are now within 0.95x-1.33x of upstream.

### Regression check on real projects (`--preset default --threads 2`, before vs after Task 1)

- **youtube-dl**: `7474 -> 7474` errors (`+0 / -0`), `8.27s -> 7.85s`
- **django**: `27672 -> 27672` errors (`+0 / -0`), `18.07s -> 19.14s`

---

## 2. Why call-site return inference (`call_site_answer`) cannot cross modules as designed

Today `call_site_return_type` / `call_site_answer` (`pyrefly/lib/alt/answers_solver.rs`,
`pyrefly/lib/alt/traits.rs`) re-solves an unannotated function's body in-place using the module's
`Bindings` and `Answers`. Extending this mechanism across modules breaks three core Pyrefly
invariants:

1. **Answer/Binding eviction vs. determinism and memory bounds (`pyrefly/lib/state/state.rs`,
   `require.rs`, `steps.rs`)**:
   - Under `Require::Exports` (dependencies), `Require::Errors` (CLI checked files and closed LSP
     files), and `Require::Indexing` (LSP index), `keep_answers()` and `keep_ast()` are `false`.
     Once module `M` completes `Step::Solutions`, `post.evict_answers()` evicts `M`'s `Answers`
     (which own its `Bindings` and `StmtFunctionDef` ASTs), leaving only `Solutions` (exported
     keys + `BindingsMetadata`).
   - `call_site_answer` requires not only `M`'s `Bindings` for keys inside `def.range`, but also
     `M`'s full `Answers` for any non-exported key outside `def.range` (private module globals,
     enclosing closures, helper bindings) that `call_site_answer` suspends to solve normally.
   - Using `M`'s `Answers` only when still resident (`TargetAnswers::Available`) would make
     checking non-deterministic (depending on worker thread scheduling in CLI and on which files
     are open in the LSP). Retaining `Answers` for every module with unannotated functions breaks
     bounded memory; re-parsing and re-binding `M` on demand violates `StepsMut` monotonicity and
     repeats work across callers.
2. **Incremental checking and LSP invalidation (`ModuleDep`, `Solutions::changed_exports`,
   `answers.rs:1444`)**:
   - Pyrefly's cross-module invalidation diffs only `Exports`, class rows in `BindingsMetadata`,
     and `Exported` keys in `Solutions` via `TypeEq`.
   - Editing `def f(x): return x + 1` in `M` to `def f(x): return str(x)` leaves `KeyExport("f")`
     unchanged as `(x: Unknown) -> Unknown`. `changed_exports` reports no change, so callers in
     other modules are never rechecked and retain stale types/diagnostics.
   - Hashing `f`'s AST body into `Solutions` is still both **unsound** (changes to a module global,
     private helper, or third module `C` that `M.f` calls can alter `M.f(1)`'s return type without
     changing `f`'s AST or `M`'s exported signature) and **harmful to LSP latency** (every edit
     inside any unannotated function body would invalidate every importer of `f`).
3. **Bounded check time across threads**:
   - `call_site_returns` is per-`ThreadState`, so parallel workers checking many importers of a
     shared unannotated utility module would repeat speculative body solves across threads.

Cross-module precision for unannotated functions would instead require an exported *summary*
stored in `Solutions` and diffed by `TypeEq` (such as inferring polymorphic/generic signatures for
simple functions during `M`'s own solve), rather than re-solving `M`'s body at call sites.

---

## 3. EVAL-1 item 11 (`AdobePassIE._extract_mvpd_auth` returning `Unknown`)

### Root cause

There is **no** cross-module discrepancy under consistent import resolution. Both inside
`youtube_dl/extractor/adobepass.py` and from other modules (such as `nbc.py`),
`AdobePassIE._extract_mvpd_auth` has the exact same return type `-> Unknown` when `youtube-dl` is
on the search path:

1. In `youtube_dl/extractor/common.py`, `InfoExtractor._download_webpage_handle` calls
   `self._webpage_read_content(urlh, ...)` in the same module with `urlh: IO[bytes] | Unknown`.
   - **Upstream** leaves `_webpage_read_content` as `Unknown`, so `_download_webpage` returns
     `Literal[False] | Unknown` (union width 2), and `_extract_mvpd_auth` (adding implicit `None`)
     returns `Literal[False] | Unknown | None` (width 3 `<= MAX_INFERRED_RETURN_UNION_WIDTH = 3`).
   - **Fork** uses call-site inference on `_webpage_read_content`, recovering `str | Unknown`.
     `_download_webpage` therefore returns `Literal[False] | str | Unknown` (width 3), and
     `_extract_mvpd_auth` (adding implicit `None`) reaches **width 4**
     (`Literal[False] | str | Unknown | None`).
2. `binding_to_type_return_type` (`pyrefly/lib/alt/solve.rs:5877`) enforces upstream's intentional
   `MAX_INFERRED_RETURN_UNION_WIDTH = 3` cap and widens the 4-member union to `Unknown`.
3. EVAL-1 observed `Literal[False] | Unknown | None` "inside its own module" because running
   `pyrefly check youtube_dl/extractor/adobepass.py` as a single file without `--search-path`
   fails `from ..utils import ...` (`missing-import`) in `common.py`, which drops `IO[bytes]` /
   `str` from `_download_webpage`, bringing `_extract_mvpd_auth` back down to 3 members.

### Experiment and decision

We tested excluding `Any`/`Unknown` from the `MAX_INFERRED_RETURN_UNION_WIDTH` count in
`pyrefly/lib/alt/solve.rs`. That restored `Literal[False] | str | Unknown | None` for
`_extract_mvpd_auth`, but introduced **+144 new errors on `youtube-dl`** (`7474 -> 7638`, including
noisy `str | tuple[...] | Unknown | None` errors from `_search_regex` and an internal error on
`Truthy` in `test_InfoExtractor.py:187`) and **dozens of false positives on `django`**
(`sqlite3/_functions.py`, `StaticNode.render`, etc.). Keeping upstream's width-3 cap avoids these
regressions and matches `INTENT.md`'s rule against trading false positives for precision.

We reverted the experimental `solve.rs` change and added a multi-module regression test
(`test_cross_module_inferred_return_consistency` in `pyrefly/tests/check/unannotated_inference.rs`)
confirming that both wide (`> 3`) and narrow (`<= 3`) inferred return unions match inside their
defining module and across module boundaries.

---

## Test results (after rebasing onto `inference` `882e139cb`)

- `cargo test -p pyrefly --test pyrefly_check_tests -- --skip test_protocol_overloaded_generic_self_non_conforming_still_rejected`:
  **4,858 passed, 0 failed** (1 skipped: `test_protocol_overloaded_generic_self_non_conforming_still_rejected`
  overflows the unoptimized debug stack identically on upstream `9a18e5519` and fork).
- `cargo test -p pyrefly --lib`: **7,827 passed, 0 failed**.
- `cargo clippy -p pyrefly --lib --bins --no-deps`: 0 warnings in modified files.
- `pyrefly_extensions` bundled-stub check on `pyrefly-final` after `touch crates/pyrefly_bundled/build.rs`: passed (`rc = 0`).
