/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

use crate::test::util::TestEnv;
use crate::testcase;

testcase!(
    test_typeof_keeps_inferred_literals,
    r#"
from typing import Literal, assert_type
from pyrefly_extensions import typeof

t = (1, "b", False)
good: typeof[t] = (1, "b", False)
bad: typeof[t] = (1, "c", False)  # E: `tuple[Literal[1], Literal['c'], Literal[False]]` is not assignable to `tuple[Literal[1], Literal['b'], Literal[False]]`
assert_type(good, tuple[Literal[1], Literal["b"], Literal[False]])
    "#,
);

testcase!(
    test_typeof_function_parameter,
    r#"
from typing import assert_type
from pyrefly_extensions import typeof

cfg = {"debug": True, "level": 3}

def load(d: typeof[cfg]) -> None:
    assert_type(d, dict[str, bool | int])

load({"debug": False})
load(1)  # E: Argument `Literal[1]` is not assignable to parameter `d` with type `dict[str, bool | int]`
    "#,
);

testcase!(
    test_typeof_annotated_variable_uses_declared_type,
    r#"
from typing import assert_type
from pyrefly_extensions import typeof

x: int | str = 42

def f(y: typeof[x]) -> None:
    assert_type(y, int | str)
    "#,
);

testcase!(
    test_typeof_reads_narrowed_type,
    r#"
from typing import assert_type
from pyrefly_extensions import typeof

def f(x: int | None) -> None:
    if x is not None:
        y: typeof[x] = 1
        assert_type(y, int)
    "#,
);

testcase!(
    test_typeof_class_body,
    r#"
from typing import assert_type
from pyrefly_extensions import typeof

class C:
    attr: int = 1
    other: typeof[attr] = 2

assert_type(C().other, int)
C().other = "x"  # E: `Literal['x']` is not assignable to attribute `other` with type `int`
    "#,
);

testcase!(
    test_typeof_dotted_names,
    TestEnv::one("mod", "X = [1, 2]"),
    r#"
from typing import assert_type
import mod
from pyrefly_extensions import typeof

class C:
    attr: str = ""

def f(a: typeof[C.attr], b: typeof[mod.X]) -> None:
    assert_type(a, str)
    assert_type(b, list[int])
    "#,
);

testcase!(
    test_typeof_in_type_alias,
    r#"
from typing import Literal, TypeAlias, assert_type
from pyrefly_extensions import typeof

t = (1, "b")
A = list[typeof[t]]
B: TypeAlias = typeof[t]
type C = dict[str, typeof[t]]

def f(a: A, b: B, c: C) -> None:
    assert_type(a, list[tuple[Literal[1], Literal["b"]]])
    assert_type(b, tuple[Literal[1], Literal["b"]])
    assert_type(c, dict[str, tuple[Literal[1], Literal["b"]]])
    "#,
);

testcase!(
    test_typeof_forward_reference,
    r#"
from typing import Literal, assert_type
from pyrefly_extensions import typeof

def f() -> typeof[later]:  # E: `later` is uninitialized
    return 1

def g() -> "typeof[later]":
    return 1

assert_type(g(), Literal[1])

later = 1
    "#,
);

testcase!(
    test_typeof_forward_reference_postponed,
    r#"
from __future__ import annotations
from typing import Literal, assert_type
from pyrefly_extensions import typeof

def f() -> typeof[later]:
    return 1

assert_type(f(), Literal[1])

later = 1
    "#,
);

testcase!(
    test_typeof_cycle,
    r#"
from __future__ import annotations
from pyrefly_extensions import typeof

x: typeof[x] = 1  # E: Circular reference to `x` in annotation
a: typeof[b] = 1  # E: Circular reference to `b` in annotation
b: typeof[a] = 2  # E: Circular reference to `a` in annotation
    "#,
);

testcase!(
    test_typeof_invalid_arguments,
    r#"
from pyrefly_extensions import typeof

z = 1
a: typeof[z + 1]  # E: Expected a name or a dotted name of a module or class attribute in `typeof`
b: typeof[[z][0]]  # E: Expected a name or a dotted name of a module or class attribute in `typeof`
c: typeof[z, z]  # E: Expected 1 argument for `typeof`, got 2
d: typeof  # E: Expected a type argument for `typeof`
e: typeof[missing]  # E: Could not find name `missing`
    "#,
);
