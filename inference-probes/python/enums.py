# Enums and literals: enum members narrow like literal unions in every form
# of comparison.
from enum import Enum, StrEnum
from typing import assert_type, Literal


class Color(Enum):
    R = 1
    G = 2
    B = 3


class Mode(StrEnum):
    READ = "r"
    WRITE = "w"


# probe: enum_eq_or_is
def enum_eq_or_is(c: Color) -> None:
    if c == Color.R or c is Color.G:
        return
    assert_type(c, Literal[Color.B])  # ideal: Literal[Color.B]


# probe: enum_in_tuple
def enum_in_tuple(c: Color) -> None:
    if c in (Color.R, Color.G):
        return
    assert_type(c, Literal[Color.B])  # ideal: Literal[Color.B]


# probe: enum_strenum_raw_eq
def enum_strenum_raw_eq(m: Mode) -> None:
    # `Mode.READ == "r"` is true at run time.
    if m == "r":
        return
    assert_type(m, Literal[Mode.WRITE])  # ideal: Literal[Mode.WRITE]


# probe: enum_value_eq
def enum_value_eq(c: Color) -> None:
    if c.value == 2:
        assert_type(c, Literal[Color.G])  # ideal: Literal[Color.G]


# probe: enum_call_value
def enum_call_value() -> None:
    assert_type(Color(1), Literal[Color.R])  # ideal: Literal[Color.R]


# probe: enum_member_as_literal
def enum_member_as_literal() -> None:
    # ideal: no error; `Mode.READ` is the string "r".
    x: Literal["r"] = Mode.READ


# probe: enum_exhaustive_return
def enum_exhaustive_return(c: Color) -> int:
    # ideal: no error; every member returns, so the end is unreachable.
    if c is Color.R:
        return 1
    elif c is Color.G:
        return 2
    elif c is Color.B:
        return 3
