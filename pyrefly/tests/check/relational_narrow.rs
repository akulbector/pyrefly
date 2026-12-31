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
    test_and_false_path,
    r#"
from typing import Literal, assert_type

def else_branch(a: bool, b: bool) -> None:
    if a and b:
        pass
    else:
        if a:
            assert_type(b, Literal[False])
        if b:
            assert_type(a, Literal[False])

def negated(a: bool, b: bool) -> None:
    if not (a and b):
        if a:
            assert_type(b, Literal[False])
"#,
);

testcase!(
    test_or_true_path,
    r#"
from typing import Literal, assert_type

def f(a: bool, b: bool) -> None:
    if a or b:
        if not a:
            assert_type(b, Literal[True])

def assert_or(x: int | None, y: str | None) -> None:
    assert x is not None or y is not None
    if x is None:
        assert_type(y, str)
"#,
);

testcase!(
    test_early_return,
    r#"
from typing import Literal, assert_type

def bools(a: bool, b: bool) -> None:
    if a and b:
        return
    if a:
        assert_type(b, Literal[False])

def flag_and_none(x: int | None, flag: bool) -> None:
    if flag and x is None:
        return
    if flag:
        assert_type(x, int)

def literal_comparison(mode: str, x: int | None) -> None:
    if mode == "fast" and x is None:
        raise ValueError()
    if mode == "fast":
        assert_type(x, int)

def three_names(a: bool, b: bool, c: bool) -> None:
    if a and b and c:
        return
    if a and b:
        assert_type(c, Literal[False])
"#,
);

testcase!(
    test_elif_and_while,
    r#"
from typing import Literal, assert_type

def elif_test(a: bool, b: bool) -> None:
    if a and b:
        pass
    elif a:
        assert_type(b, Literal[False])

def while_test(a: bool, b: bool) -> None:
    while a and b:
        a = False
    if a:
        assert_type(b, Literal[False])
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

def walrus(a: bool, b: bool, c: bool) -> None:
    if a and b:
        return
    if (a := c):
        assert_type(b, bool)

def augmented(a: bool, b: bool, c: bool) -> None:
    if a and b:
        return
    a |= c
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

// A merge keeps a clause that every incoming path implies, even if the paths state it differently.
testcase!(
    test_relation_merges,
    r#"
from typing import Literal, assert_type

def reordered(a: bool, b: bool, flag: bool) -> None:
    if flag:
        if a and b:
            return
    else:
        if b and a:
            raise ValueError()
    if a:
        assert_type(b, Literal[False])

def weaker_on_one_path(a: bool, b: bool, c: bool, flag: bool) -> None:
    if flag:
        if a and b:
            return
    else:
        if a and b and c:
            return
    if a and b:
        assert_type(c, Literal[False])
"#,
);

// A clause tests at most four names, and a path holds at most eight clauses. Beyond these limits,
// relations are dropped.
testcase!(
    test_relation_limits,
    r#"
from typing import Literal, assert_type

def four_names(a: bool, b: bool, c: bool, d: bool) -> None:
    if a and b and c and d:
        return
    if a and b and c:
        assert_type(d, Literal[False])

def five_names(a: bool, b: bool, c: bool, d: bool, e: bool) -> None:
    if a and b and c and d and e:
        return
    if a and b and c and d:
        assert_type(e, bool)

def nine_clauses(x0: bool, y0: bool, x1: bool, y1: bool, x2: bool, y2: bool, x3: bool, y3: bool, x4: bool, y4: bool, x5: bool, y5: bool, x6: bool, y6: bool, x7: bool, y7: bool, x8: bool, y8: bool) -> None:
    if x0 and y0:
        return
    if x1 and y1:
        return
    if x2 and y2:
        return
    if x3 and y3:
        return
    if x4 and y4:
        return
    if x5 and y5:
        return
    if x6 and y6:
        return
    if x7 and y7:
        return
    if x8 and y8:
        return
    if x0:
        assert_type(y0, Literal[False])
    if x7:
        assert_type(y7, Literal[False])
    if x8:
        assert_type(y8, bool)
"#,
);

// Clauses survive a multi-branch merge and overlapping clauses do not drop implied narrows.
testcase!(
    test_relation_merging_elif_and_overlapping,
    r#"
from typing import Literal, assert_type

def merging_elif(a: int | None, b: int | None, c: int | None, d: int | None, k: int) -> int:
    if a is None and b is None and c is None and d is None:
        return 0
    res = 0
    if k == 0:
        res = 1
    elif k == 1:
        res = 2
    elif k == 2:
        res = 3
    else:
        res = 4
    if a is None and b is None and c is None:
        assert_type(d, int)
    return res

def overlapping_and_literal_checks(
    a: Literal[1] | None, b: int | None, c: int | None
) -> None:
    if a is None and b is None:
        return
    if a is None and c is None:
        return
    # `a != 1` narrows `a` to `None`, which rules out `a is not None` in both clauses.
    if a != 1:
        assert_type(b, int)
        assert_type(c, int)
"#,
);

// An isinstance test joins clauses as a value test does. Its class expression may name another
// class at another test of the same text, so only the test itself is the same test.
testcase!(
    bug = "Clauses hold only value tests, so isinstance tests relate nothing",
    test_relation_isinstance,
    r#"
from typing import assert_type

def pair(x: int | str, y: int | str) -> None:
    if isinstance(x, int) and isinstance(y, int):
        return
    if isinstance(x, int):
        assert_type(y, str)  # E: assert_type(int | str, str) failed
    else:
        assert_type(y, int | str)

def mixed(x: int | str, y: int | None) -> None:
    if isinstance(x, int) or y is not None:
        if not isinstance(x, int):
            assert_type(y, int)  # E: assert_type(int | None, int) failed

def rebound_class(x: int | str, y: int | str, flag: bool) -> None:
    int_ = int
    if flag:
        if isinstance(x, int_) and isinstance(y, int_):
            return
    else:
        int_ = str
        if isinstance(x, int_) and isinstance(y, int_):
            return
    if isinstance(x, int):
        assert_type(y, int | str)
"#,
);
