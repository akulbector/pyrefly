/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! Names that the paths into a merge give different values: a later test of one name tells which
//! paths are possible, and so narrows the others, and an operation on several of them is checked
//! once for each path.

use crate::testcase;

testcase!(
    test_correlated_if_else,
    r#"
from typing import Literal, assert_type
def f(flag: bool):
    if flag:
        x, y = 1, "a"
    else:
        x, y = None, None
    if x is not None:
        assert_type(y, Literal["a"])
    else:
        assert_type(y, None)
    if y is None:
        assert_type(x, None)
"#,
);

testcase!(
    test_correlated_separate_assignments,
    r#"
from typing import Literal, assert_type
def f(flag: bool, s: str):
    if flag:
        x = s
        y = 0
    else:
        x = None
        y = None
    if x:
        assert_type(y, Literal[0])
    if isinstance(y, int):
        assert_type(x, str)
"#,
);

testcase!(
    test_correlated_three_names,
    r#"
from typing import assert_type
def f(flag: bool, a: int, b: str, c: bytes):
    if flag:
        x, y, z = a, b, c
    else:
        x, y, z = None, None, None
    if x is not None:
        assert_type(y, str)
        assert_type(z, bytes)
"#,
);

testcase!(
    test_correlated_elif,
    r#"
from typing import assert_type
def f(n: int, a: int, b: str, c: bytes):
    if n == 0:
        kind, value = "int", a
    elif n == 1:
        kind, value = "str", b
    else:
        kind, value = "bytes", c
    if kind == "str":
        assert_type(value, str)
    elif kind == "int":
        assert_type(value, int)
    else:
        assert_type(value, bytes)
"#,
);

testcase!(
    test_correlated_match,
    r#"
from typing import assert_type
def f(n: int, a: int, b: str):
    match n:
        case 0:
            kind, value = "int", a
        case _:
            kind, value = "str", b
    if kind == "int":
        assert_type(value, int)
"#,
);

testcase!(
    test_correlated_early_return,
    r#"
from typing import assert_type
def f(n: int, a: int, b: str):
    if n == 0:
        x, y = a, None
    elif n == 1:
        return
    else:
        x, y = None, b
    if x is None:
        return
    assert_type(y, None)
"#,
);

testcase!(
    test_correlated_if_without_else,
    r#"
from typing import Literal, assert_type
def f(flag: bool):
    x, y = None, None
    if flag:
        x, y = 1, "a"
    if x is not None:
        assert_type(y, Literal["a"])
"#,
);

testcase!(
    test_correlated_in_loop,
    r#"
from typing import assert_type
def f(items: list[int | str]):
    for item in items:
        if isinstance(item, int):
            x, y = item, None
        else:
            x, y = None, item
        if x is None:
            assert_type(y, str)
"#,
);

testcase!(
    test_correlated_narrowed_name,
    r#"
import datetime
def check(value: datetime.datetime | datetime.date, now: datetime.datetime) -> bool:
    lower = now
    if isinstance(value, datetime.datetime):
        pass
    else:
        lower = lower.date()
    return lower <= value
"#,
);

testcase!(
    test_correlated_chained_comparison,
    r#"
import datetime
def check(value: datetime.datetime | datetime.date, now: datetime.datetime) -> bool:
    lower = now
    upper = now
    if isinstance(value, datetime.datetime):
        pass
    else:
        lower = lower.date()
        upper = upper.date()
    return lower <= value <= upper
"#,
);

testcase!(
    test_correlated_binary_operation,
    r#"
from typing import assert_type
def f(flag: bool, a: int, b: str):
    if flag:
        x, y = a, a
    else:
        x, y = b, b
    assert_type(x + y, int | str)
"#,
);

testcase!(
    test_correlated_operands_after_narrow,
    r#"
from typing import assert_type
def f(flag: bool, a: int, b: int):
    start = end = None
    if flag:
        start = a
        end = b
    if start is not None and end is not None:
        assert_type(end - start, int)
"#,
);

testcase!(
    test_correlated_operands_after_stored_condition,
    r#"
from typing import assert_type
def f(flag: bool, a: int, b: int):
    start = end = None
    if flag:
        start = a
        end = b
    ok = start is not None and end is not None
    if ok:
        assert_type(end - start, int)
    assert_type((end - start + 1) if ok else 0, int)
"#,
);

testcase!(
    test_correlated_unpacked_operands,
    r#"
from typing import assert_type
def f(p: tuple[int, int] | tuple[str, str]):
    a, b = p
    assert_type(a + b, int | str)
    assert_type(a < b, bool)
"#,
);

testcase!(
    test_correlated_nonlocal_write,
    r#"
from typing import Literal, assert_type
def f(flag: bool):
    def change():
        nonlocal x
        x = None
    if flag:
        x, y = 1, "a"
    else:
        x, y = None, None
    change()
    if x is not None:
        assert_type(y, Literal["a"] | None)
"#,
);

testcase!(
    test_correlated_unannotated,
    r#"
import datetime
def to_naive(v):
    return v.replace(tzinfo=None)
def check(value, now: datetime.datetime) -> bool:
    lower = now
    if isinstance(value, datetime.datetime):
        value = to_naive(value)
    else:
        assert isinstance(value, datetime.date)
        lower = lower.date()
    return lower <= value
"#,
);

testcase!(
    test_correlated_keeps_earlier_narrow_of_any,
    r#"
from typing import Any, assert_type
def f(flag: bool, a: Any, b: Any):
    if flag:
        x, y = a, b
    else:
        x, y = a, None
    if y is None:
        return
    if x == "s":
        assert_type(y, Any)
"#,
);

testcase!(
    test_correlated_reassigned,
    r#"
from typing import assert_type
def f(flag: bool, s: str | None):
    if flag:
        x, y = 1, "a"
    else:
        x, y = None, None
    y = s
    if x is not None:
        assert_type(y, str | None)
"#,
);

testcase!(
    test_correlated_unrelated_paths,
    r#"
from typing import assert_type
def f(flag: bool, a: int | None, b: str | None):
    if flag:
        x, y = a, b
    else:
        x, y = None, b
    if x is not None:
        assert_type(y, str | None)
"#,
);

// Beyond four paths, the names are not correlated, to bound the cost of the check.
testcase!(
    bug = "A merge of more than four paths does not correlate its names",
    test_correlated_too_many_paths,
    r#"
from typing import assert_type
def f(n: int, a: int, b: str):
    if n == 0:
        x, y = a, a
    elif n == 1:
        x, y = b, b
    elif n == 2:
        x, y = a, a
    elif n == 3:
        x, y = b, b
    else:
        x, y = None, None
    if x is None:
        assert_type(y, int | str | None)
"#,
);

testcase!(
    test_correlated_many_siblings_and_unused_merges,
    r#"
from typing import assert_type

def unused_then_used(flag: bool, a: int, b: str, c: bytes, d: float):
    # Unused merge correlations should not interfere with later ones.
    u1, u2, u3 = 0, 0, 0
    if flag:
        u1, u2, u3 = 1, 2, 3
    else:
        u1, u2, u3 = 4, 5, 6
    _ = u1 + u2 + u3

    if flag:
        w, x, y, z = a, b, c, d
    else:
        w, x, y, z = None, None, None, None
    if w is not None:
        assert_type(x, str)
        assert_type(y, bytes)
        assert_type(z, float)
    else:
        assert_type(x, None)
        assert_type(y, None)
        assert_type(z, None)
"#,
);

// Where a branch of a conditional expression is a literal, a name assigned its value holds the
// literal wherever the test took that branch.
testcase!(
    test_correlated_conditional_expression,
    r#"
from typing import Literal, assert_type

def none_body(x: int | None) -> None:
    y = None if x is None else str(x)
    if y is not None:
        assert_type(x, int)

def none_orelse(flag: bool, n: int) -> None:
    y = n if flag else None
    if y is not None:
        assert_type(flag, Literal[True])

def bool_literals(x: int | None) -> None:
    y = True if x is None else False
    if y:
        assert_type(x, None)
    else:
        assert_type(x, int)

def int_literal(flag: bool, n: int) -> None:
    # `y != 0` cannot rule out `0` from `int`, so nothing is implied.
    y = n if flag else 0
    if y != 0:
        assert_type(flag, bool)

def both_tests(a: int | None, b: int | None) -> None:
    y = None if a is None or b is None else a + b
    if y is not None:
        assert_type(a, int)
        assert_type(b, int)

def not_literal(x: int | None, z: str | None) -> None:
    y = z if x is None else str(x)
    if y is not None:
        assert_type(x, int | None)

def reassigned(x: int | None, w: int | None) -> None:
    y = None if x is None else str(x)
    x = w
    if y is not None:
        assert_type(x, int | None)

def walrus(x: int | None, w: int | None) -> None:
    y = None if x is None else str(x := w)
    if y is not None:
        assert_type(x, int | None)

def self_test(y: int | None) -> None:
    y = None if y is None else y + 1
    if y is not None:
        assert_type(y, int)
"#,
);

testcase!(
    test_correlated_loop_break,
    r#"
from typing import assert_type
def f(items: list[int]):
    found = False
    hit = None
    for item in items:
        if item > 0:
            found = True
            hit = item
            break
    if found:
        assert_type(hit, int)
    else:
        assert_type(hit, None)
"#,
);

testcase!(
    test_correlated_while_break,
    r#"
from typing import assert_type
def f(items: list[int]):
    hit = None
    i = 0
    while i < len(items):
        if items[i] > 0:
            hit, kind = items[i], "found"
            break
        i += 1
    else:
        kind = "missing"
    if kind == "found":
        assert_type(hit, int)
"#,
);

// The path that leaves the loop at its head holds every value that its passes give the names.
testcase!(
    test_correlated_loop_break_back_edge_writes,
    r#"
from typing import assert_type
def f(items: list[int]):
    found = False
    hit = None
    for item in items:
        if item > 0:
            found = True
            hit = item
            break
        hit = str(item)
    if found:
        assert_type(hit, int)
    else:
        assert_type(hit, str | None)
"#,
);

// The breaks of a loop inside another loop are not correlated, since every pass of the outer loop
// would solve the correlation again.
testcase!(
    test_correlated_nested_loop_break,
    r#"
from typing import assert_type
def f(rows: list[list[int]]):
    for row in rows:
        found = False
        hit = None
        for item in row:
            if item > 0:
                found = True
                hit = item
                break
        if found:
            assert_type(hit, int | None)
"#,
);

testcase!(
    test_correlated_loop_head_values,
    r#"
from typing import assert_type
def f(items: list[int]):
    found = False
    hit = None
    for item in items:
        if item > 0:
            found = True
            hit = item
        if item > 10:
            break
    if found:
        assert_type(hit, int | None)
"#,
);
