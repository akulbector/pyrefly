/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! Narrowing of names that one unpacking binds from a union of tuples: a narrow of one name
//! selects the members of the union that its element allows, which narrows the other names.

use crate::testcase;

testcase!(
    test_destructured_eq,
    r#"
from typing import Literal, assert_type
def f(p: tuple[Literal["a"], int] | tuple[Literal["b"], str]) -> None:
    kind, payload = p
    if kind == "a":
        assert_type(payload, int)
    else:
        assert_type(payload, str)
    if kind != "a":
        assert_type(payload, str)
    else:
        assert_type(payload, int)
    assert_type(payload, int | str)
"#,
);

testcase!(
    test_destructured_is,
    r#"
from typing import assert_type
def f(p: tuple[None, int] | tuple[str, str]) -> None:
    error, value = p
    if error is None:
        assert_type(value, int)
    else:
        assert_type(value, str)
"#,
);

testcase!(
    test_destructured_isinstance,
    r#"
from typing import assert_type
def f(p: tuple[int, str] | tuple[str, bytes]) -> None:
    key, value = p
    if isinstance(key, int):
        assert_type(value, str)
    else:
        assert_type(value, bytes)
"#,
);

testcase!(
    test_destructured_narrow_of_other_element,
    r#"
from typing import Literal, assert_type
def f(p: tuple[Literal["a"], int] | tuple[Literal["b"], str]) -> None:
    kind, payload = p
    if isinstance(payload, int):
        assert_type(kind, Literal["a"])
    else:
        assert_type(kind, Literal["b"])
"#,
);

testcase!(
    test_destructured_early_return,
    r#"
from typing import Literal, assert_type
def f(
    p: tuple[Literal["a"], int] | tuple[Literal["b"], str] | tuple[Literal["c"], bytes],
) -> None:
    kind, payload = p
    if kind == "a":
        return
    assert_type(payload, str | bytes)
    if kind == "b":
        assert_type(payload, str)
        return
    assert_type(payload, bytes)
"#,
);

testcase!(
    test_destructured_match,
    r#"
from typing import Literal, assert_type
def f(p: tuple[Literal["a"], int] | tuple[Literal["b"], str]) -> None:
    kind, payload = p
    match kind:
        case "a":
            assert_type(payload, int)
        case _:
            assert_type(payload, str)
"#,
);

testcase!(
    test_destructured_named_tuple,
    r#"
from typing import Literal, NamedTuple, assert_type
class A(NamedTuple):
    kind: Literal["a"]
    value: int
class B(NamedTuple):
    kind: Literal["b"]
    value: str
def f(p: A | B) -> None:
    kind, value = p
    if kind == "a":
        assert_type(value, int)
    else:
        assert_type(value, str)
"#,
);

testcase!(
    test_destructured_for_loop,
    r#"
from typing import Literal, assert_type
def f(items: list[tuple[Literal["a"], int] | tuple[Literal["b"], str]]) -> None:
    for kind, payload in items:
        if kind == "a":
            assert_type(payload, int)
        else:
            assert_type(payload, str)
"#,
);

testcase!(
    test_destructured_starred,
    r#"
from typing import Literal, assert_type
def f(
    p: tuple[Literal["a"], int, bytes, int] | tuple[Literal["b"], str, str],
) -> None:
    kind, *rest, last = p
    if kind == "a":
        assert_type(last, int)
    else:
        assert_type(last, str)
"#,
);

testcase!(
    test_destructured_name_reassigned,
    r#"
from typing import Literal, assert_type
def f(p: tuple[Literal["a"], int] | tuple[Literal["b"], str], flag: bool) -> None:
    kind, payload = p
    if flag:
        kind = "a"
    if kind == "a":
        assert_type(payload, int | str)
def g(p: tuple[Literal["a"], int] | tuple[Literal["b"], str], other: int | str) -> None:
    kind, payload = p
    payload = other
    if kind == "a":
        assert_type(payload, int | str)
def h(p: tuple[Literal["a"], int] | tuple[Literal["b"], str], flag: bool) -> None:
    kind, payload = p
    while flag:
        if kind == "a":
            assert_type(payload, int | str)
        kind = "a"
"#,
);

// The names keep the values they took from the tuple, so assigning the subject changes nothing.
testcase!(
    test_destructured_subject_reassigned,
    r#"
from typing import Literal, assert_type
def f(
    p: tuple[Literal["a"], int] | tuple[Literal["b"], str],
    q: tuple[Literal["a"], str] | tuple[Literal["b"], int],
) -> None:
    subject = p
    kind, payload = subject
    subject = q
    if kind == "a":
        assert_type(payload, int)
"#,
);

// Only the elements of a tuple are the values that unpacking it binds.
testcase!(
    test_destructured_not_tuple,
    r#"
from typing import assert_type
def f(p: list[int] | list[str]) -> None:
    first, second = p
    if isinstance(first, int):
        assert_type(second, int | str)
"#,
);

testcase!(
    test_destructured_comprehension,
    r#"
from typing import Literal, assert_type
def f(items: list[tuple[Literal["a"], int] | tuple[Literal["b"], str]]) -> None:
    assert_type([payload for kind, payload in items if kind == "a"], list[int])
"#,
);

testcase!(
    test_destructured_stored_condition,
    r#"
from typing import Literal, assert_type
def f(p: tuple[Literal["a"], int] | tuple[Literal["b"], str]) -> None:
    kind, payload = p
    is_a = kind == "a"
    if is_a:
        assert_type(payload, int)
"#,
);

testcase!(
    bug = "Only the names of one level of an unpacking narrow each other",
    test_destructured_nested,
    r#"
from typing import Literal, assert_type
def f(p: tuple[Literal["a"], tuple[int, int]] | tuple[Literal["b"], tuple[str, bytes]]) -> None:
    kind, (x, y) = p
    if kind == "a":
        assert_type(x, int)  # E: assert_type(int | str, int) failed
        assert_type(y, int)  # E: assert_type(bytes | int, int) failed
    else:
        assert_type(x, str)  # E: assert_type(int | str, str) failed
    if isinstance(y, bytes):
        assert_type(kind, Literal["b"])  # E: assert_type(Literal['a', 'b'], Literal['b']) failed
        assert_type(x, str)

def deeper(
    p: tuple[Literal["a"], tuple[int, tuple[int]]] | tuple[Literal["b"], tuple[str, tuple[str]]],
) -> None:
    kind, (_, (z,)) = p
    if kind == "b":
        assert_type(z, str)  # E: assert_type(int | str, str) failed

def reassigned(p: tuple[Literal["a"], tuple[int, int]] | tuple[Literal["b"], tuple[str, str]], s: str) -> None:
    kind, (x, y) = p
    x = s
    if kind == "a":
        assert_type(x, str)
        assert_type(y, int)  # E: assert_type(int | str, int) failed
"#,
);

// Inside a loop, a name read before the loop holds the value of the loop's head, which the rest
// of the loop may assign, so the narrows of its siblings do not apply even where nothing does.
testcase!(
    bug = "Names unpacked before a loop do not narrow each other in the loop",
    test_destructured_while_loop,
    r#"
from typing import Literal, assert_type
def f(p: tuple[Literal["a"], int] | tuple[Literal["b"], str], flag: bool) -> None:
    kind, payload = p
    while flag:
        if kind == "a":
            assert_type(payload, int | str)
"#,
);

// A narrow that a clause relating several names implies narrows the other names as well.
testcase!(
    test_destructured_implied_by_clause,
    r#"
from typing import Literal, assert_type
def f(p: tuple[Literal["a"], int] | tuple[Literal["b"], str], flag: bool) -> None:
    kind, payload = p
    if flag or kind == "a":
        if not flag:
            assert_type(kind, Literal["a"])
            assert_type(payload, int)
"#,
);
