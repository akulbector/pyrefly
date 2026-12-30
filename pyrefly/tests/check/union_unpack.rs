/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! Tests for `Union[*Ts]` and `Union[*tuple[...]]`, the union of a tuple's element types.

use crate::testcase;

testcase!(
    test_union_unpack_concrete_tuple,
    r#"
from typing import Union, assert_type

def f(x: Union[*tuple[int, str]]) -> None:
    assert_type(x, int | str)

f(1)
f("hi")
f(1.0)  # E: Argument `float` is not assignable to parameter `x` with type `int | str`
"#,
);

testcase!(
    test_union_unpack_unbounded_tuple,
    r#"
from typing import Union, assert_type

def f(x: Union[*tuple[int, ...]], y: Union[*tuple[str, *tuple[int, ...], bytes]]) -> None:
    assert_type(x, int)
    assert_type(y, str | int | bytes)
"#,
);

testcase!(
    test_union_unpack_nested_and_mixed,
    r#"
from typing import Never, Union, Unpack, assert_type

def f(
    a: Union[*tuple[int, *tuple[str, bool]]],
    b: Union[*tuple[int, str], float],
    c: Union[*tuple[()]],
    d: Union[*tuple[()], int],
    e: int | Unpack[tuple[str, bytes]],
) -> None:
    assert_type(a, int | str | bool)
    assert_type(b, int | str | float)
    assert_type(c, Never)
    assert_type(d, int)
    assert_type(e, int | str | bytes)
"#,
);

testcase!(
    test_union_unpack_class_type_var_tuple,
    r#"
from typing import Generic, Never, TypeVarTuple, Union, assert_type

Ts = TypeVarTuple("Ts")

class Box(Generic[*Ts]):
    attr: Union[*Ts]
    def get(self) -> Union[*Ts]: ...
    def put(self, x: Union[*Ts]) -> None: ...
    def maybe(self) -> Union[*Ts, None]: ...

def test(b: Box[int, str], e: Box[()], one: Box[bytes]) -> None:
    assert_type(b.get(), int | str)
    assert_type(b.attr, int | str)
    assert_type(b.maybe(), int | str | None)
    b.put(1)
    b.put("x")
    b.put(b"x")  # E: Argument `Literal[b'x']` is not assignable to parameter `x` with type `int | str`
    assert_type(e.get(), Never)
    assert_type(one.get(), bytes)
"#,
);

testcase!(
    test_union_unpack_pep604,
    r#"
from typing import Generic, TypeVarTuple, Union, Unpack, assert_type

Ts = TypeVarTuple("Ts")

class Box(Generic[*Ts]):
    def a(self) -> int | Union[*Ts]: ...
    def b(self) -> int | Unpack[Ts]: ...

def test(b: Box[str, bytes]) -> None:
    assert_type(b.a(), int | str | bytes)
    assert_type(b.b(), int | str | bytes)
"#,
);

testcase!(
    test_union_unpack_in_generic_body,
    r#"
from typing import Union, reveal_type

def f[*Ts](x: Union[*Ts], *args: *Ts) -> Union[*Ts]:
    reveal_type(x)  # E: revealed type: Union[*Ts]
    y: object = x
    z: int = x  # E: `Union[*Ts]` is not assignable to `int`
    for a in args:
        return a
    return x
"#,
);

testcase!(
    test_union_unpack_infer_from_varargs,
    r#"
from typing import Never, Union, assert_type

def h[*Ts](*args: *Ts) -> Union[*Ts]: ...

assert_type(h(1, "a"), int | str)
assert_type(h(), Never)
"#,
);

testcase!(
    test_union_unpack_infer_from_argument,
    r#"
from typing import Union, assert_type

def infer[*Ts](x: Union[*Ts]) -> tuple[*Ts]: ...

assert_type(infer(1), tuple[int])
assert_type(infer("hi"), tuple[str])

def u(x: int | str) -> None:
    assert_type(infer(x), tuple[int | str])

# An argument that is an element of what another argument solved `Ts` to adds nothing.
def mix[*Ts](t: tuple[*Ts], y: Union[*Ts]) -> tuple[*Ts]: ...

assert_type(mix((1, "a"), "b"), tuple[int, str])
mix((1, "a"), b"b")  # E: Argument `Literal[b'b']` is not assignable to parameter `y` with type `int | str`

# Several arguments do not show the order or number of the elements, so each one is a
# possible one-element tuple.
def two[*Ts](x: Union[*Ts], y: Union[*Ts]) -> tuple[*Ts]: ...

assert_type(two(1, "a"), tuple[int] | tuple[str])
"#,
);

testcase!(
    test_union_unpack_type_alias,
    r#"
from typing import Union, assert_type

type U[*Ts] = Union[*Ts]

def f(x: U[int, str]) -> None:
    assert_type(x, int | str)
"#,
);

testcase!(
    test_unpack_outside_union_still_rejected,
    r#"
from typing import TypeVarTuple, Unpack

Ts = TypeVarTuple("Ts")

def f(x: Unpack[Ts]) -> None: ...  # E: `Unpack` is not allowed in this context
def g(x: Unpack[tuple[int, str]]) -> None: ...  # E: `Unpack` is not allowed in this context
"#,
);
