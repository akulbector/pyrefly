/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! Narrowing by `"key" in x`, `callable(x)` and `hasattr(x, "name")`.

use crate::testcase;

testcase!(
    bug = "An open TypedDict that does not declare the key should be removed by default",
    test_in_typed_dict_union,
    r#"
from typing import Literal, TypedDict, assert_type

class A(TypedDict):
    kind: Literal["a"]
    x: int

class B(TypedDict):
    kind: Literal["b"]
    y: str

def f(v: A | B) -> None:
    if "x" in v:
        assert_type(v, A | B)
    else:
        assert_type(v, B)
    "#,
);

// A subclass of a non-final class can define `__call__`, so `callable` keeps such a class,
// intersected with a callable type. Final classes without `__call__` are removed.
testcase!(
    test_callable_non_callable_union,
    r#"
from typing import Any, Callable, Never, assert_type, final, reveal_type

@final
class F: ...

class G: ...

def f(x: int | str) -> None:
    if callable(x):
        reveal_type(x)  # E: revealed type: (((...) -> Unknown) & int) | (((...) -> Unknown) & str)
        assert_type(x(), Any)
    else:
        assert_type(x, int | str)

def final_classes(x: bool | F | G) -> None:
    if callable(x):
        reveal_type(x)  # E: revealed type: ((...) -> Unknown) & G

def single_final_class(x: bool) -> None:
    if callable(x):
        assert_type(x, Never)

# A member that is callable already is the result, as in mypy and pyright.
def callable_member(x: int | Callable[[], int]) -> None:
    if callable(x):
        assert_type(x, Callable[[], int])
    else:
        assert_type(x, int)
    "#,
);

testcase!(
    bug = "An attribute that `hasattr` proves to exist should have type `object` when strict",
    test_hasattr_attribute_type,
    r#"
from typing import Any, assert_type

def f(o: object) -> None:
    if hasattr(o, "name"):
        assert_type(o.name, Any)
    "#,
);
