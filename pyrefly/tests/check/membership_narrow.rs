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

testcase!(
    bug = "`callable` should keep non-final classes, intersected with a callable type",
    test_callable_non_callable_union,
    r#"
from typing import assert_type, reveal_type

def f(x: int | str) -> None:
    if callable(x):
        reveal_type(x)  # E: revealed type: Never
    else:
        assert_type(x, int | str)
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
