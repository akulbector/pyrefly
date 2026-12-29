# Fork intent

This fork of [Pyrefly](https://github.com/pyrefly-org/pyrefly) aims to give Python the best type
inference possible for real programs. TypeScript is a source of ideas, not a feature list or a
ceiling: we borrow what works for Python, adapt or skip what does not, and go further where Python
code gives the checker more information than TypeScript uses.

The typing PEPs, the typing spec and upstream acceptance are not constraints. When a rule throws
away information that is logically available, the fork may ignore it. Python's runtime semantics
are a constraint: a narrowing must hold for what the program can actually do at run time, or be
behind a setting that says it is a deliberate trade-off.

## The motivating problem

The checker should use every fact that the control flow proves, including facts from negative
branches. For example:

```python
def f(a: bool, b: bool) -> None:
    if a and b:
        pass
    else:
        if a:
            reveal_type(b)  # Literal[False]: `a and b` was false and `a` is true
```

Pyrefly, pyright, mypy and TypeScript all reveal `bool` here, because they track narrowing for each
variable separately and drop facts that relate two variables.

## Principles

- Use every fact the program proves. Negative branches carry as much information as positive ones.
- Prefer precise types, but never at the cost of false errors on correct code. Each new kind of
  precision is tested on real projects before it is on by default.
- Separate inference limits from Python semantics. A subclass can override `__eq__`, `__bool__` or
  `__call__`; a `Flag` enum value can combine members; a list can change between a check and a
  use. Where a narrowing depends on such an assumption, it is a setting.
- Keep check time bounded. New analyses have size limits and fall back to the previous behavior.

## Decisions so far

- Write narrowing functions with `TypeIs` (PEP 742), which narrows in both branches. The fork does
  not change `TypeGuard` (PEP 647), which by design narrows only in the positive branch.
- Literal unions already narrow to the remaining members in `else` branches. Enums should behave the
  same way in every form of comparison: `==`, `is`, `in`, comparisons with raw values on `StrEnum`
  and `IntEnum`, and comparisons on `.value` and `.name`.
- `StrEnum` and `IntEnum` members may be used where their literal value is expected
  (`S.A` where `Literal["a"]` is expected), but not the other way around.
- Literal preservation through generics is opt-in per type parameter, like TypeScript's
  `<const T>`. Applying it to every type parameter caused false errors.
- With no config file, the fork uses full inference rather than the minimal `basic` preset.

## Planned work

1. A scored suite of inference probes, compared with pyright and TypeScript.
2. Quick wins: enum narrowing fixes, destructured discriminants, `in` narrowing on TypedDict
   unions, `callable()` and `hasattr()` narrowing, and a `typeof[x]` special form.
3. Facts that relate several variables, so the example above reveals `Literal[False]`.
4. Correlated values, such as `y = None if x is None else str(x)` followed by a check on `y`.
5. Precise data shapes: opt-in literal preservation through generics, per-key types for dict
   literals across function calls, and `Union[*Ts]`.
6. Inference for unannotated code: return types from call sites, and attribute types from every
   method that assigns them.

## Keeping up with upstream

The `inference` branch merges `upstream/main` every two weeks. A merge that conflicts or fails tests
goes to a separate `upstream-sync/<date>` branch for review instead.
