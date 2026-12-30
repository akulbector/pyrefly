# Correlated values: names whose types depend on each other because they were
# assigned together, or because one was computed from a test on the other.
import re
from typing import assert_type


# probe: corr_conditional_expr
def corr_conditional_expr(x: int | None) -> None:
    y = None if x is None else str(x)
    if y is not None:
        assert_type(x, int)  # ideal: int


# probe: corr_branch_assign
def corr_branch_assign(flag: bool, n: int, s: str) -> None:
    if flag:
        a, b = n, s
    else:
        a, b = None, None
    if a is not None:
        assert_type(b, str)  # ideal: str


# probe: corr_stored_condition
def corr_stored_condition(x: int | None) -> None:
    ok = x is not None
    if ok:
        assert_type(x, int)  # ideal: int


# probe: corr_stored_and
def corr_stored_and(h: str) -> int:
    start: int | None = None
    end: int | None = None
    m = re.search(r"(\d+)-(\d+)", h)
    if m:
        start = int(m.group(1))
        end = int(m.group(2))
    ok = start is not None and end is not None
    # ideal: no error; `ok` is true only when both are `int`.
    return (end - start + 1) if ok else 0


# probe: corr_derived_op
def corr_derived_op(flag: bool, n: int, m: int, s: str, t: str) -> None:
    if flag:
        a, b = n, m
    else:
        a, b = s, t
    # ideal: no error; `a + b` is `int + int` or `str + str`.
    assert_type(a + b, int | str)


# probe: corr_loop_flag
def corr_loop_flag(items: list[int]) -> None:
    found = False
    hit = None
    for item in items:
        if item > 0:
            found = True
            hit = item
            break
    if found:
        assert_type(hit, int)  # ideal: int
