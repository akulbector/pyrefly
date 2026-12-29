/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

use crate::testcase;

testcase!(
    test_enum_not_in_literal_container,
    r#"
from enum import Enum
from typing import Literal, assert_type

class C(Enum):
    R = 1
    G = 2
    B = 3

def f(c: C) -> None:
    if c in (C.R, C.G):
        assert_type(c, Literal[C.R, C.G])
    else:
        assert_type(c, Literal[C.B])
    if c not in [C.R, C.G]:
        assert_type(c, Literal[C.B])
    if c not in {C.R}:
        assert_type(c, Literal[C.G, C.B])
    "#,
);

testcase!(
    test_enum_in_container_variable,
    r#"
from enum import Enum
from typing import assert_type

class C(Enum):
    R = 1
    G = 2

def f(c: C, xs: list[C]) -> None:
    if c in xs:
        assert_type(c, C)
    else:
        assert_type(c, C)
    "#,
);

testcase!(
    test_str_enum_compared_with_value,
    r#"
from enum import StrEnum
from typing import Literal, assert_type

class S(StrEnum):
    A = "a"
    B = "b"
    X = "x"

def f(s: S) -> None:
    if s == "a":
        assert_type(s, Literal[S.A])
    else:
        assert_type(s, Literal[S.B, S.X])
    if s != "a" and s != "b":
        assert_type(s, Literal[S.X])
    if s in ("a", "b"):
        assert_type(s, Literal[S.A, S.B])
    else:
        assert_type(s, Literal[S.X])
    "#,
);

testcase!(
    test_int_enum_compared_with_value,
    r#"
from enum import IntEnum
from typing import Literal, assert_type

class I(IntEnum):
    ONE = 1
    TWO = 2

def f(i: I) -> None:
    if i == 1:
        assert_type(i, Literal[I.ONE])
    else:
        assert_type(i, Literal[I.TWO])
    if i != 2:
        assert_type(i, Literal[I.ONE])
    if i not in (1, 3):
        assert_type(i, Literal[I.TWO])
    "#,
);

testcase!(
    test_str_enum_value_comparison_exhaustive,
    r#"
from enum import StrEnum

class S(StrEnum):
    A = "a"
    B = "b"

def f(s: S) -> int:
    if s == "a":
        return 1
    elif s == "b":
        return 2
    "#,
);

// A user-defined `__eq__` can make a member equal to any value, so a comparison with a raw
// value tells us nothing.
testcase!(
    test_str_enum_custom_eq_compared_with_value,
    r#"
from enum import StrEnum
from typing import assert_type

class S(StrEnum):
    A = "a"
    B = "b"

    def __eq__(self, other: object) -> bool:
        return True

    def __hash__(self) -> int:
        return 0

def f(s: S) -> None:
    if s == "a":
        assert_type(s, S)
    else:
        assert_type(s, S)
    "#,
);

testcase!(
    test_plain_enum_compared_with_value,
    r#"
from enum import Enum
from typing import assert_type

class C(Enum):
    R = 1
    G = 2

def f(c: C) -> None:
    if c != 1:
        assert_type(c, C)
    if c not in (1, 2):
        assert_type(c, C)
    "#,
);

testcase!(
    test_flag_enum_not_narrowed_to_members,
    r#"
from enum import Flag, IntFlag
from typing import assert_type

class F(Flag):
    A = 1
    B = 2

class G(IntFlag):
    A = 1
    B = 2

def f(x: F, y: G) -> None:
    if x == F.A:
        pass
    else:
        assert_type(x, F)
    if x not in (F.A, F.B):
        assert_type(x, F)
    if y != 1:
        assert_type(y, G)
    if y.value != 1:
        assert_type(y, G)
    "#,
);

testcase!(
    test_enum_value_and_name_comparison,
    r#"
from enum import Enum
from typing import Literal, assert_type

class C(Enum):
    R = 1
    G = 2
    B = 3

def f(c: C) -> None:
    if c.value == 1:
        assert_type(c, Literal[C.R])
    else:
        assert_type(c, Literal[C.G, C.B])
    if c.value != 1:
        assert_type(c, Literal[C.G, C.B])
    if c.value in (1, 2):
        assert_type(c, Literal[C.R, C.G])
    else:
        assert_type(c, Literal[C.B])
    if c.name == "R":
        assert_type(c, Literal[C.R])
    else:
        assert_type(c, Literal[C.G, C.B])
    "#,
);

testcase!(
    test_enum_value_comparison_exhaustive,
    r#"
from enum import Enum

class C(Enum):
    R = 1
    G = 2

def f(c: C) -> int:
    if c.value == 1:
        return 1
    elif c.value == 2:
        return 2
    "#,
);

testcase!(
    test_enum_value_comparison_non_literal_values,
    r#"
from enum import Enum
from typing import assert_type

def get() -> int: ...

class C(Enum):
    R = get()
    G = get()

def f(c: C) -> None:
    if c.value == 1:
        assert_type(c, C)
    else:
        assert_type(c, C)
    "#,
);

testcase!(
    test_enum_call_with_literal_value,
    r#"
from enum import Enum
from typing import Literal, assert_type

class C(Enum):
    R = 1
    G = 2

def f(x: int) -> None:
    assert_type(C(1), Literal[C.R])
    assert_type(C(value=2), Literal[C.G])
    assert_type(C(3), C)
    assert_type(C(x), C)
    "#,
);
