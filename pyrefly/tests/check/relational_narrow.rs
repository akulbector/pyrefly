/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! Narrowing from facts that relate several names, such as `not a or not b` on the path on which
//! `a and b` is false.

use crate::testcase;

testcase!(
    bug = "The false path of `a and b` forgets that `a` and `b` are not both true",
    test_and_false_path,
    r#"
from typing import assert_type

def else_branch(a: bool, b: bool) -> None:
    if a and b:
        pass
    else:
        if a:
            assert_type(b, bool)  # should be Literal[False]
        if b:
            assert_type(a, bool)  # should be Literal[False]

def negated(a: bool, b: bool) -> None:
    if not (a and b):
        if a:
            assert_type(b, bool)  # should be Literal[False]
"#,
);

testcase!(
    bug = "The true path of `a or b` forgets that `a` or `b` is true",
    test_or_true_path,
    r#"
from typing import assert_type

def f(a: bool, b: bool) -> None:
    if a or b:
        if not a:
            assert_type(b, bool)  # should be Literal[True]

def assert_or(x: int | None, y: str | None) -> None:
    assert x is not None or y is not None
    if x is None:
        assert_type(y, str | None)  # should be str
"#,
);

testcase!(
    bug = "A terminating `if a and b` forgets that `a` and `b` are not both true",
    test_early_return,
    r#"
from typing import assert_type

def bools(a: bool, b: bool) -> None:
    if a and b:
        return
    if a:
        assert_type(b, bool)  # should be Literal[False]

def flag_and_none(x: int | None, flag: bool) -> None:
    if flag and x is None:
        return
    if flag:
        assert_type(x, int | None)  # should be int

def literal_comparison(mode: str, x: int | None) -> None:
    if mode == "fast" and x is None:
        raise ValueError()
    if mode == "fast":
        assert_type(x, int | None)  # should be int

def three_names(a: bool, b: bool, c: bool) -> None:
    if a and b and c:
        return
    if a and b:
        assert_type(c, bool)  # should be Literal[False]
"#,
);

testcase!(
    bug = "Tests after an `elif` or a `while` loop forget that the earlier test was false",
    test_elif_and_while,
    r#"
from typing import assert_type

def elif_test(a: bool, b: bool) -> None:
    if a and b:
        pass
    elif a:
        assert_type(b, bool)  # should be Literal[False]

def while_test(a: bool, b: bool) -> None:
    while a and b:
        a = False
    if a:
        assert_type(b, bool)  # should be Literal[False]
"#,
);

// A clause holds only while none of its names change, and only where it holds on every path.
testcase!(
    test_relation_invalidated,
    r#"
from typing import assert_type

def reassigned(a: bool, b: bool, c: bool) -> None:
    if a and b:
        return
    a = c
    if a:
        assert_type(b, bool)

def deleted(a: bool, b: bool, c: bool) -> None:
    if a and b:
        return
    del b
    b = c
    if a:
        assert_type(b, bool)

def one_branch(a: bool, b: bool, flag: bool) -> None:
    if flag:
        if a and b:
            return
    if a:
        assert_type(b, bool)

def nonterminating(a: bool, b: bool) -> None:
    if a and b:
        pass
    if a:
        assert_type(b, bool)

def loop_backedge(a: bool, b: bool, items: list[int]) -> None:
    if a and b:
        return
    for _ in items:
        if a:
            assert_type(b, bool)
        b = True
"#,
);

// The narrows that a relation implies use the current types, so a test that does not rule out
// the other names' cases implies nothing.
testcase!(
    test_relation_not_implied,
    r#"
from typing import assert_type

def other_test(x: int | None, y: int | None, z: int) -> None:
    if x is None and y is None:
        return
    if z:
        assert_type(y, int | None)
    if x:
        # `x` may be `0`, so `y` may be `None`.
        assert_type(y, int | None)
"#,
);
