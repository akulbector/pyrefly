# Facts that relate several names: a false `a and b` means that if `a` is true,
# `b` is false. Checkers that narrow each name on its own lose these facts.
from typing import assert_type, Literal


# probe: rel_and_else
def rel_and_else(a: bool, b: bool) -> None:
    if a and b:
        pass
    else:
        if a:
            assert_type(b, Literal[False])  # ideal: Literal[False]


# probe: rel_and_early_return
def rel_and_early_return(a: bool, b: bool) -> None:
    if a and b:
        return
    if a:
        assert_type(b, Literal[False])  # ideal: Literal[False]


# probe: rel_or_then_not
def rel_or_then_not(a: bool, b: bool) -> None:
    if a or b:
        if not a:
            assert_type(b, Literal[True])  # ideal: Literal[True]


# probe: rel_none_pair
def rel_none_pair(x: int | None, y: int | None) -> None:
    if x is None and y is None:
        return
    if x is None:
        assert_type(y, int)  # ideal: int


# probe: rel_elif
def rel_elif(x: int | None, y: str | None) -> None:
    if x is None and y is None:
        pass
    elif x is None:
        assert_type(y, str)  # ideal: str


# probe: rel_isinstance_pair
def rel_isinstance_pair(x: int | str, y: int | str) -> None:
    if isinstance(x, int) and isinstance(y, int):
        return
    if isinstance(x, int):
        assert_type(y, str)  # ideal: str
