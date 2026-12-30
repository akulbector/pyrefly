/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! Narrowing by `"key" in x`, `callable(x)` and `hasattr(x, "name")`.

use pyrefly_config::base::TypedDictKeyNarrowing;

use crate::test::util::TestEnv;
use crate::testcase;

testcase!(
    test_in_typed_dict_union,
    r#"
from typing import Literal, TypedDict, assert_type

class A(TypedDict):
    kind: Literal["a"]
    x: int

class B(TypedDict):
    kind: Literal["b"]
    y: str

class C(TypedDict, extra_items=int):
    z: str

def f(v: A | B) -> None:
    if "x" in v:
        assert_type(v, A)
    else:
        assert_type(v, B)

# A TypedDict that declares extra items may hold the key.
def extra_items(v: A | C) -> None:
    if "x" in v:
        assert_type(v, A | C)

# If no member declares the key, the members stay, so the branch is not unreachable.
def no_member_declares_key(v: A | B) -> None:
    if "w" in v:
        assert_type(v, A | B)
    "#,
);

// An open TypedDict may hold the key as an extra item, so only closed TypedDicts are removed.
testcase!(
    test_in_typed_dict_union_sound,
    TestEnv::new().with_typed_dict_key_narrowing(TypedDictKeyNarrowing::Sound),
    r#"
from typing import TypedDict, assert_type

class A(TypedDict):
    x: int

class B(TypedDict):
    y: str

class Closed(TypedDict, closed=True):
    y: str

def f(v: A | B) -> None:
    if "x" in v:
        assert_type(v, A | B)
    else:
        assert_type(v, B)

def closed(v: A | Closed) -> None:
    if "x" in v:
        assert_type(v, A)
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
    test_hasattr_attribute_type,
    r#"
from typing import Any, assert_type

def f(o: object) -> None:
    if hasattr(o, "name"):
        assert_type(o.name, Any)
    "#,
);

testcase!(
    test_hasattr_attribute_type_strict,
    TestEnv::new().enable_strict_hasattr_narrowing(),
    r#"
from typing import assert_type

class N:
    name: str

def f(o: object) -> None:
    if hasattr(o, "name"):
        assert_type(o.name, object)
        o.name.upper()  # E: Object of class `object` has no attribute `upper`

# A member that declares the attribute keeps its type for it.
def union(o: N | int) -> None:
    if hasattr(o, "name"):
        assert_type(o.name, str | object)
    "#,
);
