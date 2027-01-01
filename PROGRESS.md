# Progress

Status of the work planned in [INTENT.md](INTENT.md), as of 2027-01-01. The `inference` branch is
upstream commit `9a18e5519` plus the commits listed here. Every feature has its own test file under
`pyrefly/tests/check/`.

## Done

| Work item | Tests | What it does |
|---|---|---|
| 2. Enum narrowing | `enum_narrow.rs` | `in`/`not in` with members; `StrEnum` and `IntEnum` compared with raw values; `.value` and `.name` comparisons; `C(1)` gives the member. |
| 2. Destructured discriminants | `destructured_narrow.rs` | After `kind, payload = p`, a test on `kind` narrows `payload`, and the reverse. After `kind, (x, y) = p`, a test on `kind` narrows `x` and `y`. |
| 2. `in`, `callable`, `hasattr` | `membership_narrow.rs` | `"k" in v` on TypedDict unions; `callable(x)` no longer gives `Never`; options `typed-dict-key-narrowing` and `strict-hasattr-narrowing`. |
| 2. `typeof` | `type_of.rs` | `typeof[x]` from the bundled `typing_plus` module. |
| 3. Facts relating several names | `relational_narrow.rs` | The `a and b` example in INTENT.md reveals `Literal[False]`. Works through `or`, `assert`, early returns, `elif` and `while`, and for `isinstance` tests as well as value tests. |
| 4. Correlated values | `correlated_values.rs` | Names assigned together in branches keep their combinations. Narrowing one narrows the others, and operations on them are checked once per combination (at most 4). After `y = None if x is None else str(x)`, a test of `y` narrows `x`; this works when a branch of the conditional expression is a literal. The values that names get at a loop's `break`s are correlated after the loop. |
| 5. Literal preservation | `literal.rs` | `def f[T: Const](x: T)` keeps literal types. `StrEnum`/`IntEnum` members are assignable to their literal values (option `enum-member-literal-compat`). |
| 5. Per-key dict types | `dict_shapes.rs` | Dict literals keep per-key types after `append`, in list literals, and when joined at a merge. |
| 5. `Union[*Ts]` | `union_unpack.rs` | `Union[*Ts]` and `Union[*tuple[...]]`. |
| 6. Unannotated code | `unannotated_inference.rs` | Return types of calls to unannotated functions are inferred from the arguments. Attribute types join assignments from every method. An attribute set to an empty container gets its element types from calls such as `append` on it in the class's methods. |
| 6. Fewer false errors | `dict_shapes.rs`, `class_overrides.rs`, `unannotated_inference.rs`, `flow_branching.rs` | Later dict literals and `update()` add keys; later appends to an empty list add element types; class-level values are defaults that methods can widen; overrides of `pass`-only base methods may return anything; direct recursion is inferred; a name that a loop sets where it clears a flag counts as set wherever the flag is clear. |
| Language server | `pyrefly/lib/test/lsp/inlay_hint.rs` | Hover, completion and go-to-definition show the fork's types. Inlay hints never insert a per-key dict type or `HasAttr`. See [LSP-EVAL.md](LSP-EVAL.md). |
| Check time | `relational_narrow.rs`, `correlated_values.rs` | Generated worst-case files check at most 1.33 times as long as upstream, down from almost 3 times. See [ROUGH-EDGES.md](ROUGH-EDGES.md). |
| Defaults | `auto_config.md` | With no config file, inference uses the `default` preset. Errors are no more severe than under `default`. |

Item 1 is [inference-probes/](inference-probes/README.md): 68 probes scored for the fork, upstream,
pyright and TypeScript. The fork passes 68, upstream 33, pyright 38, and TypeScript 33 of the 60 it
has counterparts for ([results](inference-probes/RESULTS.md)). The probes were written after the
features, by the same process that built them, so they cover what the fork does well more than what
pyright or TypeScript do well. The real-project evaluations below are the better test.

## Evaluation on real projects

Two evaluations compared the branch with upstream on attrs, flask, httpx, rich, black, youtube-dl and
django. Their reports are not in the repository.

Under `--preset default`, in the second evaluation:

| Project | Upstream errors removed | New errors |
|---|---|---|
| django | 144 | 53 |
| youtube-dl | 91 | 22 |

Most removed errors were upstream false positives. Fixes made after the second evaluation removed
more of the new errors; that has not been measured again. There were no crashes. Check time under
`--preset default` is 9% higher on django and 19% higher on youtube-dl. With no config file,
unannotated projects take about 3 times as long as upstream's `basic` fallback, which is about what
upstream costs with `--preset default`.

## Known problems

- Attributes set to `None` before their real value still give errors (upstream and pyright do too).
- A misspelled dict key is reported only for local dicts that are never passed on, changed or
  captured. Elsewhere, a key that no literal names reads as `Any`.
- `typing_plus` exists only for the type checker. Code must import it under `TYPE_CHECKING`.
- Names unpacked before a loop do not narrow. After `kind, (x, y) = p`, a test on `x` or `y` does not
  narrow `kind`, because a narrow of `p[1][1]` narrows `p[1]` but not `p`.
- Correlated values are not used for call argument lists.
- Call-site inference does not cross modules. ROUGH-EDGES.md explains why it would break incremental
  checking.
- In the language server, rechecking youtube-dl after an edit takes 1.5 times as long as upstream.
- Code outside a class that gives an attribute's container elements of another type gets errors,
  as it does for attribute assignments. Django's tests assign lists of tuples to
  `EmailMessage.attachments`, whose methods append `EmailAttachment` and `MIMEBase` values.
- A class whose methods make many calls such as `append` on its attributes checks up to 1.8 times as
  long, because each call is checked twice.
