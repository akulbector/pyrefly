# False-positive traps: correct code that a checker narrowing or inferring too
# eagerly would reject. Every probe here passes if the checker reports nothing.
import datetime
from enum import Flag
from typing import assert_type, Literal


# probe: trap_flag_enum
class Perm(Flag):
    R = 1
    W = 2


def trap_flag_enum(p: Perm) -> None:
    if p is Perm.R:
        return
    if p is Perm.W:
        return
    # `Perm.R | Perm.W` is neither member, so `p` is still a `Perm`.
    assert_type(p, Perm)  # ideal: Perm


# probe: trap_eq_override
class Token:
    def __init__(self, text: str) -> None:
        self.text = text

    def __eq__(self, other: object) -> bool:
        return self.text == other


def trap_eq_override(x: Literal["a"] | Token) -> None:
    if x == "a":
        # `Token("a") == "a"` is true, so `x` may still be a `Token`.
        assert_type(x, Literal["a"] | Token)  # ideal: Literal["a"] | Token


# probe: trap_type_is_else
def trap_type_is_else(x: int | str) -> None:
    if type(x) is int:
        pass
    else:
        # A `bool` is an `int` whose type is not `int`.
        assert_type(x, int | str)  # ideal: int | str


# probe: trap_append_mixed
def trap_append_mixed() -> None:
    items = []
    items.append(1)
    items.append("a")  # ideal: no error


# probe: trap_loop_prev
def trap_loop_prev(xs: list[int]) -> None:
    first = True
    for x in xs:
        if first:
            prev = x
            first = False
        else:
            print(prev + x)  # ideal: no error; `prev` is bound after the first pass


# probe: trap_literal_attr
Shape = Literal["crop", "visible"]


class Render:
    def __init__(self, mode: Shape) -> None:
        self.mode: Shape = mode


class Live:
    def __init__(self, mode: Shape = "crop") -> None:
        self.mode = mode
        self.render = Render(mode)

    def stop(self) -> None:
        self.mode = "visible"
        self.render.mode = self.mode  # ideal: no error


# probe: trap_class_default
class TextInput: ...


class Wrapper:
    def __init__(self, inner):
        self.inner = inner


class Field:
    widget = TextInput

    def __init__(self, widget=None):
        widget = widget or self.widget
        if isinstance(widget, type):
            widget = widget()
        self.widget = widget  # ideal: no error


def trap_class_default(f: Field) -> None:
    f.widget = Wrapper(f.widget)  # ideal: no error


# probe: trap_correlated_isinstance
def trap_correlated_isinstance(
    value: datetime.datetime | datetime.date, now: datetime.datetime
) -> bool:
    lower = now
    if isinstance(value, datetime.datetime):
        value = value.replace(tzinfo=None)
    else:
        lower = lower.date()
    # ideal: no error; both sides are `datetime` or both are `date`.
    return lower <= value
